use std::sync::Arc;

use nalgebra::Vector3;
use picogk::{Result, Voxels};
use shapekernel::frames::FramesType;
use shapekernel::modulations::{
    LineModulation, LineModulationCoord, SurfaceModulation, SurfaceModulationLine,
};
use shapekernel::prelude::*;

use crate::rover_wheel::RoverWheelData;
use crate::tread::WheelTread;
use crate::tread_patterns::{TreadPattern, TreadPattern03};
use crate::wheel_elements::{RectHoles, RosettaStruts, WheelElements};
use crate::WheelLayer;

/// Build the “Wheel_02” preset from the upstream C# reference.
pub fn build() -> Result<Arc<RoverWheelData>> {
    let outer_radius = 120.0f32;
    let hub_radius = 30.0f32;
    let ref_width = 60.0f32;

    // Full upper contour modulation points (C# `Wheel_02.aGetFullUpperHeightPoints`).
    let control_points = vec![
        Vector3::new(0.6 * ref_width, 0.0, 0.0),
        Vector3::new(1.0 * ref_width, 0.0, 0.6),
        Vector3::new(1.0 * ref_width, 0.0, 1.0),
        Vector3::new(0.0 * ref_width, 0.0, 1.0),
    ];
    let spline = ControlPointSpline::new(control_points);
    let full_upper = spline.points(100);

    // Full lower points: mirror upper at the Z plane (negate X).
    let full_lower = full_upper
        .iter()
        .map(|&p| Vector3::new(-p.x, p.y, p.z))
        .collect::<Vec<_>>();

    // Build wheel bounding lens (used for inner radius frames).
    let lower_mod = width_modulation_from_points(&full_lower);
    let upper_mod = width_modulation_from_points(&full_upper);

    let mut wheel = BaseLens::new(LocalFrame::new(), ref_width, hub_radius, outer_radius);
    wheel.set_height(lower_mod, upper_mod);

    // Inner radius frames (`SetInnerRadiusPoints`).
    let n_samples = 100usize;
    let mut inner_points = Vec::with_capacity(n_samples);
    for i in 0..n_samples {
        let hr = i as f32 / (n_samples - 1) as f32;
        inner_points.push(wheel.surface_point(hr, 0.0, 0.0));
    }
    let inner_frames = Frames::from_points_type(&inner_points, FramesType::MinRotation, 0.5);

    // Outer/tread frames + upper/lower height frames (`SetOuterPoints`).
    let (outer_frames, upper_frames, lower_frames) =
        RoverWheelData::build_outer_frames(hub_radius, outer_radius, &full_upper, &full_lower);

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
    // Ported from C# `RoverWheel.oGetWidthModulation`.
    let line = LineModulation::from_discrete_points(
        points.to_vec(),
        LineModulationCoord::X,
        LineModulationCoord::Z,
    );
    SurfaceModulation::from_line(line, SurfaceModulationLine::Second)
}

/// Construct the full voxel geometry for the Wheel_02 preset.
pub fn vox_construct(fast: bool) -> Result<Voxels> {
    let wheel = build()?;

    let pattern: Arc<dyn TreadPattern> = Arc::new(TreadPattern03);
    let tread = WheelTread::new(wheel.outer_radius_frames.clone(), pattern);
    let vox_tread = tread.vox_get_profile()?;

    // Layers + elements (ported from C# `Wheel_02.voxConstruct`).
    let layer_01 = WheelLayer::new(Arc::clone(&wheel), 0.02, 0.20);
    let layer_02 = WheelLayer::new(Arc::clone(&wheel), 0.20, 0.60);
    let layer_03 = WheelLayer::new(Arc::clone(&wheel), 0.60, 0.80);
    let layer_04 = WheelLayer::new(Arc::clone(&wheel), 0.80, 0.90);
    let layer_05 = WheelLayer::new(Arc::clone(&wheel), 0.90, 1.00);

    let steps = if fast { 30 } else { 100 };
    let curve_samples = if fast { 120 } else { 500 };

    let e01 = RectHoles::new_with_steps(layer_01.clone(), 20, 4.0, steps);
    let e02 = RosettaStruts::new_with_curve_samples(layer_02.clone(), 10, 4.0, curve_samples);
    let e03 = RectHoles::new_with_steps(layer_03.clone(), 10, 2.0, steps);
    let e04 = RosettaStruts::new_with_curve_samples(layer_04.clone(), 50, 2.0, curve_samples);
    let e05 = RectHoles::new_with_steps(layer_05.clone(), 20, 2.0, steps);

    let vox_01 = e01.vox_construct()?;
    let vox_02 = e02.vox_construct()?;
    let vox_03 = e03.vox_construct()?;
    let vox_04 = e04.vox_construct()?;
    let vox_05 = e05.vox_construct()?;

    let mut vox_wheel = wheel.vox_get_layer(0.0, 0.02)?;
    vox_wheel.bool_add(&vox_01);
    vox_wheel.bool_add(&vox_02);
    vox_wheel.bool_add(&vox_03);
    vox_wheel.bool_add(&vox_04);
    vox_wheel.bool_add(&vox_05);
    vox_wheel.bool_add(&vox_tread);
    Ok(vox_wheel)
}
