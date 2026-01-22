use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output")?;

    let frame = LocalFrame::with_position(Vector3::zeros());
    let cylinder = BaseCylinder::new(frame, 40.0, 10.0);
    let vox = cylinder.vox_construct()?;
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_cylinder.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("cylinder: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
