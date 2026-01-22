use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output")?;

    let frame = LocalFrame::with_position(Vector3::zeros());
    let sphere = BaseSphere::new(frame, 20.0);
    let vox = sphere.vox_construct()?;
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_sphere.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("sphere: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
