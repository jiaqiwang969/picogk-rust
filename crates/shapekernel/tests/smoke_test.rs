#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use shapekernel::prelude::*;

#[test]
fn base_sphere_vox_smoke() -> picogk::Result<()> {
    let _lib = picogk::Library::init(0.5)?;
    let sphere = BaseSphere::new(LocalFrame::with_position(Vector3::zeros()), 20.0);
    let vox = sphere.vox_construct()?;
    assert!(vox.is_valid());
    assert!(vox.volume_mm3() > 0.0);
    Ok(())
}

#[test]
fn base_box_vox_smoke() -> picogk::Result<()> {
    let _lib = picogk::Library::init(0.5)?;
    let b = BaseBox::new(
        LocalFrame::with_position(Vector3::zeros()),
        20.0,
        10.0,
        15.0,
    );
    let vox = b.vox_construct()?;
    assert!(vox.is_valid());
    assert!(vox.volume_mm3() > 0.0);
    Ok(())
}

#[test]
fn base_pipe_segment_vox_smoke() -> picogk::Result<()> {
    let _lib = picogk::Library::init(0.5)?;
    let seg = BasePipeSegment::new(
        LocalFrame::with_position(Vector3::zeros()),
        30.0,
        5.0,
        10.0,
        LineModulation::new_const(std::f32::consts::PI),
        LineModulation::new_const(0.5 * std::f32::consts::PI),
        PipeSegmentMethod::MidRange,
    );
    let vox = seg.vox_construct()?;
    assert!(vox.is_valid());
    assert!(vox.volume_mm3() > 0.0);
    Ok(())
}

#[test]
fn lattice_pipe_vox_smoke() -> picogk::Result<()> {
    let _lib = picogk::Library::init(0.5)?;
    let pipe = LatticePipe::new(LocalFrame::with_position(Vector3::zeros()), 20.0, 3.0);
    let vox = pipe.vox_construct()?;
    assert!(vox.is_valid());
    assert!(vox.volume_mm3() > 0.0);
    Ok(())
}
