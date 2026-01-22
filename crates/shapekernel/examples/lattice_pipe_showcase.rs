use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // basic
    let frame1 = LocalFrame::with_position(Vector3::new(-50.0, 0.0, 0.0));
    let pipe1 = LatticePipe::new(frame1, 60.0, 10.0);

    // modulated
    let frame2 = LocalFrame::with_position(Vector3::new(50.0, -50.0, 0.0));
    let mut pipe2 = LatticePipe::new(frame2, 60.0, 10.0);
    pipe2.set_radius(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));

    // spined (polyline-based)
    let control = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 40.0, 0.0),
        Vector3::new(0.0, 50.0, 20.0),
        Vector3::new(0.0, 60.0, 60.0),
    ];
    let frames = Frames::from_points_target_x(&control, Vector3::y(), 0.5);
    let mut pipe3 = LatticePipe::from_frames(frames, 5.0);
    pipe3.set_radius(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));

    let mut vox = pipe1.vox_construct()?;
    vox.bool_add(&pipe2.vox_construct()?);
    vox.bool_add(&pipe3.vox_construct()?);

    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/lattice_pipe_showcase.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("lattice_pipe_showcase: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
