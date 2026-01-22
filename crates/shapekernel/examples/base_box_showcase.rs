use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output")?;

    // Basic box
    let frame1 = LocalFrame::with_position(Vector3::new(-30.0, 0.0, 0.0));
    let box1 = BaseBox::new(frame1, 20.0, 10.0, 15.0);

    // Modulated box (kept at moderate resolution for runtime)
    let frame2 = LocalFrame::with_position(Vector3::new(30.0, 0.0, 0.0));
    let mut box2 = BaseBox::new(frame2, 20.0, 20.0, 20.0);
    box2.set_width(LineModulation::new_func(|lr| 10.0 - 3.0 * (8.0 * lr).cos()));
    box2.set_depth(LineModulation::new_func(|lr| 8.0 - 1.0 * (40.0 * lr).cos()));
    box2.set_length_steps(80);
    box2.set_width_steps(80);
    box2.set_depth_steps(80);

    let mut vox = box1.vox_construct()?;
    let vox2 = box2.vox_construct()?;
    vox.bool_add(&vox2);

    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_box_showcase.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("box_showcase: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
