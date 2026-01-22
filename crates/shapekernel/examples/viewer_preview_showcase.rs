use nalgebra::Vector3;
use shapekernel::prelude::*;

/// Minimal viewer-based showcase for `shapekernel::sh::preview_*` helpers.
///
/// By default, the window will close automatically after a short wait. Use
/// `--keep-open` to keep it open until you close it manually.
fn main() -> picogk::Result<()> {
    std::fs::create_dir_all("output/viewer")?;

    let keep_open = std::env::args().any(|a| a == "--keep-open");
    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);

    let lights_file = "../PicoGK/ViewerEnvironment/PicoGKDefaultEnv.zip";

    picogk::Library::go(
        0.5,
        move || {
            // Shapes
            let sphere = BaseSphere::new(
                LocalFrame::with_position(Vector3::new(-30.0, 0.0, 0.0)),
                12.0,
            );
            let mesh = sphere.msh_construct().expect("sphere mesh");
            shapekernel::sh::preview_mesh(mesh, shapekernel::cp::clr_blue(), 0.9, 0.4, 0.7)
                .expect("preview mesh");

            let box1 = BaseBox::new(
                LocalFrame::with_position(Vector3::new(30.0, 0.0, 0.0)),
                15.0,
                20.0,
                10.0,
            );
            let vox = box1.vox_construct().expect("box voxels");
            shapekernel::sh::preview_voxels(vox, shapekernel::cp::clr_red(), 0.9, 0.4, 0.7)
                .expect("preview voxels");

            // Frames + wireframe helpers
            let frame = LocalFrame::with_position(Vector3::new(0.0, -30.0, 0.0));
            shapekernel::sh::preview_frame(frame, 10.0).expect("preview frame");
            shapekernel::sh::preview_circle(frame, 8.0, shapekernel::cp::clr_black())
                .expect("preview circle");
            shapekernel::sh::preview_circle_section(
                frame,
                2.0,
                shapekernel::cp::clr_green(),
                0.9,
                0.4,
                0.7,
            )
            .expect("preview circle section");

            let cyl = BaseCylinder::new(
                LocalFrame::with_position(Vector3::new(0.0, 30.0, 0.0)),
                30.0,
                8.0,
            );
            shapekernel::sh::preview_cylinder_wireframe(&cyl, shapekernel::cp::clr_black(), 4, 8)
                .expect("preview cylinder wireframe");

            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some("output/viewer"),
        Some("shapekernel_viewer.log"),
        Some("."),
        Some(lights_file),
        !keep_open,
    )
}
