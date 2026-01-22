use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Define a simple profile curve in the XZ plane.
    let profile = vec![
        Vector3::new(8.0, 0.0, 0.0),
        Vector3::new(12.0, 0.0, 15.0),
        Vector3::new(6.0, 0.0, 30.0),
        Vector3::new(10.0, 0.0, 45.0),
    ];

    // Frames along the profile: local X points radially outward, local Z follows the tangent.
    let frames = Frames::from_points_type(&profile, FramesType::Cylindrical, 0.5);
    let axis = LocalFrame::new();
    let revolve = BaseRevolve::new(axis, frames, 2.0, 2.0);

    let vox = revolve.vox_construct()?;
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_revolve.stl")?;

    Ok(())
}
