use std::sync::Arc;

use picogk::{Result, Voxels};

use crate::tread::WheelTread;
use crate::tread_patterns::{TreadPattern, TreadPattern02};
use crate::wheel_elements::{RectHoles, RosettaStruts, SpiralStruts, TubeStruts, WheelElements};
use crate::wheels::wheel_02;
use crate::WheelLayer;

/// Construct the full voxel geometry for the Wheel_01 preset.
pub fn vox_construct(fast: bool) -> Result<Voxels> {
    // Wheel_01 shares the same contour definition as Wheel_02 in the upstream code.
    let wheel = wheel_02::build()?;

    let pattern = if fast {
        TreadPattern02 {
            ribs: 20,
            radius_steps: 15,
        }
    } else {
        TreadPattern02::default()
    };
    let pattern: Arc<dyn TreadPattern> = Arc::new(pattern);
    let tread = WheelTread::new(wheel.outer_radius_frames.clone(), pattern);
    let vox_tread = tread.vox_get_tread_layer(3.0, 2.0)?;

    let layer_01 = WheelLayer::new(Arc::clone(&wheel), 0.05, 0.20);
    let layer_02 = WheelLayer::new(Arc::clone(&wheel), 0.20, 0.60);
    let layer_03 = WheelLayer::new(Arc::clone(&wheel), 0.60, 0.80);
    let layer_04 = WheelLayer::new(Arc::clone(&wheel), 0.80, 0.90);
    let layer_05 = WheelLayer::new(Arc::clone(&wheel), 0.90, 1.00);

    let steps = if fast { 30 } else { 100 };
    let curve_samples = if fast { 120 } else { 500 };

    let mut e01 = SpiralStruts::new(layer_01.clone(), 16, 2.5);
    e01.curve_samples = curve_samples;

    let e02 = RectHoles::new_with_steps(layer_02.clone(), 20, 4.0, steps);

    let mut e03 = TubeStruts::new(layer_03.clone(), 36, 2.0);
    if fast {
        e03.circle_samples = 40;
    }
    let mut e04 = TubeStruts::new(layer_04.clone(), 72, 1.0);
    if fast {
        e04.circle_samples = 40;
    }

    let e05 = RosettaStruts::new_with_curve_samples(layer_05.clone(), 60, 2.0, curve_samples);

    let vox_01 = e01.vox_construct()?;
    let vox_02 = e02.vox_construct()?;
    let vox_03 = e03.vox_construct()?;
    let vox_04 = e04.vox_construct()?;
    let vox_05 = e05.vox_construct()?;

    let mut vox_wheel = wheel.vox_get_layer(0.0, 0.05)?;
    vox_wheel.bool_add(&vox_01);
    vox_wheel.bool_add(&vox_02);
    vox_wheel.bool_add(&vox_03);
    vox_wheel.bool_add(&vox_04);
    vox_wheel.bool_add(&vox_05);
    vox_wheel.bool_add(&vox_tread);
    Ok(vox_wheel)
}
