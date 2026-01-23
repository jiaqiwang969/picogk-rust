use std::sync::Arc;

use picogk::{Result, Voxels};

use crate::tread::WheelTread;
use crate::tread_patterns::{TreadPattern, TreadPattern03};
use crate::wheel_elements::{EgyptianStruts, RectHoles, TubeStruts, WheelElements};
use crate::wheels::wheel_02;
use crate::WheelLayer;

/// Construct the full voxel geometry for the Wheel_03 preset.
pub fn vox_construct(fast: bool) -> Result<Voxels> {
    let wheel = wheel_02::build()?;

    let pattern: Arc<dyn TreadPattern> = Arc::new(TreadPattern03);
    let tread = WheelTread::new(wheel.outer_radius_frames.clone(), pattern);
    let vox_tread = tread.vox_get_profile()?;

    let layer_01 = WheelLayer::new(Arc::clone(&wheel), 0.10, 0.50);
    let layer_02 = WheelLayer::new(Arc::clone(&wheel), 0.50, 0.85);
    let layer_03 = WheelLayer::new(Arc::clone(&wheel), 0.85, 1.00);

    let steps = if fast { 30 } else { 100 };
    let curve_samples = if fast { 120 } else { 500 };

    let mut e01 = EgyptianStruts::new(layer_01.clone(), 16, 5.0);
    e01.curve_samples = curve_samples;

    let e02 = RectHoles::new_with_steps(layer_02.clone(), 20, 4.0, steps);

    let mut e03 = TubeStruts::new(layer_03.clone(), 50, 2.0);
    if fast {
        e03.circle_samples = 40;
    }

    let vox_01 = e01.vox_construct()?;
    let vox_02 = e02.vox_construct()?;
    let vox_03 = e03.vox_construct()?;

    let mut vox_wheel = wheel.vox_get_layer(0.0, 0.10)?;
    vox_wheel.bool_add(&vox_01);
    vox_wheel.bool_add(&vox_02);
    vox_wheel.bool_add(&vox_03);
    vox_wheel.bool_add(&vox_tread);
    Ok(vox_wheel)
}
