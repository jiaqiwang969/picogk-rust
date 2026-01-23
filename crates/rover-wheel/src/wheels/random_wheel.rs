use std::sync::Arc;

use nalgebra::Vector3;
use picogk::{Result, Voxels};
use shapekernel::frames::FramesType;
use shapekernel::modulations::{
    LineModulation, LineModulationCoord, SurfaceModulation, SurfaceModulationLine,
};
use shapekernel::prelude::*;
use shapekernel::uf::UfRandom;

use crate::rover_wheel::RoverWheelData;
use crate::tread::WheelTread;
use crate::tread_patterns::{TreadPattern, TreadPattern01, TreadPattern02, TreadPattern03};
use crate::wheel_elements::{
    EgyptianStruts, RectHoles, RosettaStruts, SpiralStruts, TubeStruts, WheelElements,
};
use crate::WheelLayer;

/// Construct a randomized wheel (ported from `RandomWheel.cs`).
pub fn vox_construct(seed: u64, fast: bool) -> Result<Voxels> {
    let mut rng = UfRandom::seeded(seed);

    // Key dimensions.
    let outer_radius = shapekernel::uf::f_get_random_linear_seeded(80.0, 200.0, &mut rng);
    let hub_radius = shapekernel::uf::f_get_random_linear_seeded(30.0, 50.0, &mut rng);
    let ref_width = shapekernel::uf::f_get_random_linear_seeded(40.0, 90.0, &mut rng);

    // Upper contour control points (C# `RandomWheel.aGetFullUpperHeightPoints`).
    let hub_ratio = shapekernel::uf::f_get_random_linear_seeded(0.4, 0.9, &mut rng);
    let round_ratio = shapekernel::uf::f_get_random_linear_seeded(0.5, 0.9, &mut rng);

    let control_points = vec![
        Vector3::new(hub_ratio * ref_width, 0.0, 0.0),
        Vector3::new(1.0 * ref_width, 0.0, round_ratio),
        Vector3::new(1.0 * ref_width, 0.0, 1.0),
        Vector3::new(0.0 * ref_width, 0.0, 1.0),
    ];
    let spline = ControlPointSpline::new(control_points);
    let full_upper = spline.points(100);
    let full_lower = full_upper
        .iter()
        .map(|&p| Vector3::new(-p.x, p.y, p.z))
        .collect::<Vec<_>>();

    let wheel = build_wheel_data(
        outer_radius,
        hub_radius,
        ref_width,
        &full_upper,
        &full_lower,
    )?;

    // Random tread.
    let vox_tread = random_tread(Arc::clone(&wheel), fast, &mut rng)?;

    // Random layers.
    let mut layers: Vec<WheelLayer> = Vec::new();
    let mut start_ratio = 0.05f32;
    let end_ratio = 0.97f32;

    let vox_solid_inner = wheel.vox_get_layer(0.0, start_ratio)?;
    let vox_solid_outer = wheel.vox_get_layer(end_ratio, 1.0)?;

    loop {
        let mut layer = random_layer(Arc::clone(&wheel), start_ratio, &mut rng);
        if layer.end_length_ratio >= end_ratio {
            layer.end_length_ratio = end_ratio;
            layers.push(layer);
            break;
        }
        start_ratio = layer.end_length_ratio;
        layers.push(layer);
    }

    // Random elements per layer.
    let mut element_vox: Vec<Voxels> = Vec::new();
    for layer in &layers {
        let vox = random_elements(layer.clone(), fast, &mut rng)?.vox_construct()?;
        element_vox.push(vox);
    }

    // Assemble.
    let mut vox_wheel = vox_solid_inner;
    vox_wheel.bool_add(&vox_tread);

    let vox_elements = Voxels::combine_all(element_vox.iter())?;
    vox_wheel.bool_add(&vox_elements);
    vox_wheel.bool_add(&vox_solid_outer);
    Ok(vox_wheel)
}

fn build_wheel_data(
    outer_radius: f32,
    hub_radius: f32,
    ref_width: f32,
    full_upper: &[Vector3<f32>],
    full_lower: &[Vector3<f32>],
) -> Result<Arc<RoverWheelData>> {
    let lower_mod = width_modulation_from_points(full_lower);
    let upper_mod = width_modulation_from_points(full_upper);

    let mut wheel_lens = BaseLens::new(LocalFrame::new(), ref_width, hub_radius, outer_radius);
    wheel_lens.set_height(lower_mod, upper_mod);

    // Inner radius frames.
    let n_samples = 100usize;
    let mut inner_points = Vec::with_capacity(n_samples);
    for i in 0..n_samples {
        let hr = i as f32 / (n_samples - 1) as f32;
        inner_points.push(wheel_lens.surface_point(hr, 0.0, 0.0));
    }
    let inner_frames = Frames::from_points_type(&inner_points, FramesType::MinRotation, 0.5);

    let (outer_frames, upper_frames, lower_frames) =
        RoverWheelData::build_outer_frames(hub_radius, outer_radius, full_upper, full_lower);

    Ok(Arc::new(RoverWheelData {
        hub_radius_mm: hub_radius,
        outer_radius_mm: outer_radius,
        ref_width_mm: ref_width,
        upper_height_frames: upper_frames,
        lower_height_frames: lower_frames,
        inner_radius_frames: inner_frames,
        outer_radius_frames: outer_frames,
    }))
}

fn width_modulation_from_points(points: &[Vector3<f32>]) -> SurfaceModulation {
    let line = LineModulation::from_discrete_points(
        points.to_vec(),
        LineModulationCoord::X,
        LineModulationCoord::Z,
    );
    SurfaceModulation::from_line(line, SurfaceModulationLine::Second)
}

fn random_tread(wheel: Arc<RoverWheelData>, fast: bool, rng: &mut UfRandom) -> Result<Voxels> {
    let pattern_index =
        (shapekernel::uf::f_get_random_linear_seeded(0.0, 3.0, rng) as i32).clamp(0, 2);
    let pattern: Arc<dyn TreadPattern> = match pattern_index {
        0 => Arc::new(TreadPattern01),
        1 => {
            let pat = if fast {
                TreadPattern02 {
                    ribs: 20,
                    radius_steps: 15,
                }
            } else {
                TreadPattern02::default()
            };
            Arc::new(pat)
        }
        _ => Arc::new(TreadPattern03),
    };

    let tread = WheelTread::new(wheel.outer_radius_frames.clone(), pattern);
    let profile = shapekernel::uf::b_get_random_bool_seeded(rng);
    if profile {
        tread.vox_get_profile()
    } else {
        let outwards = shapekernel::uf::f_get_random_linear_seeded(1.0, 4.0, rng);
        let inwards = shapekernel::uf::f_get_random_linear_seeded(1.0, 2.0, rng);
        tread.vox_get_tread_layer(outwards, inwards)
    }
}

fn random_layer(wheel: Arc<RoverWheelData>, start_ratio: f32, rng: &mut UfRandom) -> WheelLayer {
    let mut end_ratio = start_ratio + shapekernel::uf::f_get_random_linear_seeded(0.05, 0.55, rng);
    end_ratio = end_ratio.min(0.97);
    WheelLayer::new(wheel, start_ratio, end_ratio)
}

fn random_elements(
    layer: WheelLayer,
    fast: bool,
    rng: &mut UfRandom,
) -> Result<Box<dyn WheelElements>> {
    let symmetry = shapekernel::uf::f_get_random_linear_seeded(8.0, 30.0, rng).max(1.0) as u32;
    let wall = shapekernel::uf::f_get_random_linear_seeded(1.0, 3.0, rng);

    let idx = (shapekernel::uf::f_get_random_linear_seeded(0.0, 5.0, rng) as i32).clamp(0, 4);

    let steps = if fast { 30 } else { 100 };
    let curve_samples = if fast { 120 } else { 500 };

    let out: Box<dyn WheelElements> = match idx {
        0 => {
            let mut e = EgyptianStruts::new(layer, symmetry, wall);
            e.curve_samples = curve_samples;
            Box::new(e)
        }
        1 => Box::new(RectHoles::new_with_steps(layer, symmetry, wall, steps)),
        2 => Box::new(RosettaStruts::new_with_curve_samples(
            layer,
            symmetry,
            wall,
            curve_samples,
        )),
        3 => {
            let mut e = SpiralStruts::new(layer, symmetry, wall);
            e.curve_samples = curve_samples;
            Box::new(e)
        }
        _ => {
            let mut e = TubeStruts::new(layer, symmetry, wall);
            if fast {
                e.circle_samples = 40;
            }
            Box::new(e)
        }
    };

    Ok(out)
}
