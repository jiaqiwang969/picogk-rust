use nalgebra::Vector3;
use picogk::{ImageGrayScale, Library};
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Build a simple synthetic grayscale image (0..1).
    let width = 128;
    let height = 64;
    let mut img = ImageGrayScale::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let fx = x as f32 / (width - 1) as f32;
            let fy = y as f32 / (height - 1) as f32;
            let v = 0.5 + 0.5 * (10.0 * fx).sin() * (6.0 * fy).cos();
            img.set_value(x, y, v);
        }
    }

    let frame = LocalFrame::with_position(Vector3::zeros());
    let logo = BaseLogoBox::new(frame, 20.0, 60.0, img, |gray| gray * 5.0);

    let vox = logo.vox_construct()?;
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/base_logo_box.stl")?;

    Ok(())
}
