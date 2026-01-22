use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;
use std::sync::Arc;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // basic
    let frame1 = LocalFrame::with_position(Vector3::new(-50.0, 0.0, 0.0));
    let pipe1 = BasePipe::new(frame1, 60.0, 10.0, 20.0);

    // transformed
    let frame2 = LocalFrame::with_position(Vector3::new(0.0, 0.0, 0.0));
    let mut pipe2 = BasePipe::new(frame2, 60.0, 10.0, 20.0);
    pipe2.set_transformation(Arc::new(|pt: Vector3<f32>| {
        let new_x = pt.y + 0.2 * pt.z - 50.0;
        let new_y = 0.5 * pt.z + 50.0;
        let new_z = 0.5 * pt.x;
        Vector3::new(new_x, new_y, new_z)
    }));

    // modulated (outer radius uses a line modulation over length)
    let frame3 = LocalFrame::with_position(Vector3::new(50.0, -50.0, 0.0));
    let mut pipe3 = BasePipe::new(frame3, 60.0, 2.0, 40.0);
    pipe3.set_length_steps(200);
    let outer_line = LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos());
    pipe3.set_radius(
        SurfaceModulation::new_const(6.0),
        SurfaceModulation::from_line(outer_line, SurfaceModulationLine::Second),
    );

    // spined (polyline-based)
    let control = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 40.0, 0.0),
        Vector3::new(0.0, 50.0, 20.0),
        Vector3::new(0.0, 60.0, 60.0),
    ];
    let frames = Frames::from_points_target_x(&control, Vector3::y(), 0.5);
    let pipe4 = BasePipe::from_frames(frames, 10.0, 12.0);

    let mut vox = pipe1.vox_construct()?;
    let vox2 = pipe2.vox_construct()?;
    let vox3 = pipe3.vox_construct()?;
    let vox4 = pipe4.vox_construct()?;

    vox.bool_add(&vox2);
    vox.bool_add(&vox3);
    vox.bool_add(&vox4);

    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_pipe_showcase.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("pipe_showcase: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
