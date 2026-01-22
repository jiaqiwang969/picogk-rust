use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // basic
    let frame1 = LocalFrame::with_position(Vector3::new(-50.0, 0.0, 0.0));
    let seg1 = BasePipeSegment::new(
        frame1,
        60.0,
        20.0,
        40.0,
        LineModulation::new_const(std::f32::consts::PI),
        LineModulation::new_const(0.5 * std::f32::consts::PI),
        PipeSegmentMethod::MidRange,
    );

    // modulated range + modulated radii
    let frame2 = LocalFrame::with_position(Vector3::new(-50.0, 50.0, 0.0));
    let mut seg2 = BasePipeSegment::new(
        frame2,
        60.0,
        2.0,
        40.0,
        LineModulation::new_const(std::f32::consts::PI),
        LineModulation::new_func(|lr| {
            0.5 * std::f32::consts::PI + 0.25 * std::f32::consts::PI * (40.0 * lr).cos()
        }),
        PipeSegmentMethod::MidRange,
    );
    seg2.set_length_steps(200);
    let outer_line = LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos());
    seg2.set_radius(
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
    let seg3 = BasePipeSegment::from_frames(
        frames,
        10.0,
        12.0,
        LineModulation::new_func(|lr| -std::f32::consts::PI * lr),
        LineModulation::new_const(std::f32::consts::PI),
        PipeSegmentMethod::MidRange,
    );

    let mut vox = seg1.vox_construct()?;
    vox.bool_add(&seg2.vox_construct()?);
    vox.bool_add(&seg3.vox_construct()?);

    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_pipe_segment_showcase.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("pipe_segment_showcase: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
