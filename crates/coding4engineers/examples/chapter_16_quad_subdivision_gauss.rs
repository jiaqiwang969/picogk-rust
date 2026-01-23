// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_16/chapter_16.cs` (QuadSubdivision.RunGauss example).

use coding4engineers::chapter16::quad_subdivision::build_quad_subdivision_gauss;
use picogk::{ColorFloat, Library, PolyLine};
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("repo root should be two parents above crate")
        .to_path_buf()
}

fn main() -> picogk::Result<()> {
    let mut voxel_size_mm: f32 = 0.5;
    let mut no_viewer = false;
    let mut keep_open = false;
    let mut out_dir: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--voxel-size" => {
                voxel_size_mm = args
                    .next()
                    .ok_or_else(|| {
                        picogk::Error::InvalidParameter("--voxel-size needs a value".into())
                    })?
                    .parse()
                    .map_err(|_| picogk::Error::InvalidParameter("invalid --voxel-size".into()))?;
            }
            "--output" => {
                out_dir = Some(PathBuf::from(args.next().ok_or_else(|| {
                    picogk::Error::InvalidParameter("--output needs a value".into())
                })?));
            }
            "--no-viewer" => no_viewer = true,
            "--keep-open" => keep_open = true,
            other => {
                return Err(picogk::Error::InvalidParameter(format!(
                    "Unknown arg: {other}"
                )));
            }
        }
    }

    let root = repo_root();
    let out_dir = out_dir.unwrap_or_else(|| root.join("output/coding4engineers/chapter_16"));
    std::fs::create_dir_all(&out_dir)?;

    let out_dir_for_task = out_dir.clone();
    let run = move || -> picogk::Result<()> {
        let scene = build_quad_subdivision_gauss(30, 30)?;

        scene
            .subdiv_mesh
            .save_stl(out_dir_for_task.join("QuadSubdivisionGauss.stl"))?;

        if let Ok(viewer) = Library::viewer() {
            let clr = |hex: &str| ColorFloat::from_hex(hex).expect("valid hex");
            viewer.set_group_material(1, clr("22"), 0.1, 0.5);
            viewer.set_group_material(2, clr("FFAAAADD"), 0.5, 0.5);

            viewer.add_mesh_owned(scene.base_mesh, 1);

            // Draw row/column grid lines (mirrors the C# example).
            for x in 0..scene.grid.size_x {
                let mut poly = PolyLine::new(clr("9999FF"))?;
                for y in 0..scene.grid.size_y {
                    poly.add_vertex(scene.grid.get(x, y));
                }
                viewer.add_polyline(poly, 0);
            }

            for y in 0..scene.grid.size_y {
                let mut poly = PolyLine::new(clr("99FF99"))?;
                for x in 0..scene.grid.size_x {
                    poly.add_vertex(scene.grid.get(x, y));
                }
                viewer.add_polyline(poly, 0);
            }

            viewer.add_mesh_owned(scene.subdiv_mesh, 2);
        }

        Ok(())
    };

    if no_viewer {
        let _lib = Library::init(voxel_size_mm)?;
        run()?;
        return Ok(());
    }

    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);

    let log_dir = out_dir.join("viewer");
    std::fs::create_dir_all(&log_dir)?;

    let lights_file = root.join("ViewerEnvironment").join("PicoGKDefaultEnv.zip");
    let log_dir_str = log_dir.to_string_lossy().to_string();
    let root_str = root.to_string_lossy().to_string();
    let lights_str = lights_file.to_string_lossy().to_string();

    Library::go(
        voxel_size_mm,
        move || {
            run().expect("chapter 16 quad subdivision gauss run");
            if !keep_open {
                std::thread::sleep(std::time::Duration::from_secs_f32(wait_secs));
            }
        },
        Some(&log_dir_str),
        Some("chapter_16_quad_subdivision_gauss.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}
