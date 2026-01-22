use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: Generate a simple shape with convex and concave corners.
    let box1 = BaseBox::new(LocalFrame::new(), 10.0, 40.0, 30.0);
    let box2 = BaseBox::new(LocalFrame::new(), 40.0, 40.0, 10.0);

    let mut vox = box1.vox_construct()?;
    vox.bool_add(&box2.vox_construct()?);

    // Step 2: Apply fillet (over-offset with rounding).
    let vox_fillet = vox.vox_fillet(3.0)?;

    // Step 3: Export.
    shapekernel::sh::export_voxels_to_stl(&vox_fillet, "output/over_offset_fillet.stl")?;

    Ok(())
}
