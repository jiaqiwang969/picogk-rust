// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_13/chapter_13.cs` (MakeBeams example).

use coding4engineers::chapter13::make_beams::build_beam_pipe;
use picogk::{ColorFloat, Library};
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
    let out_dir = out_dir.unwrap_or_else(|| root.join("output/coding4engineers/chapter_13"));
    std::fs::create_dir_all(&out_dir)?;

    let out_dir_for_task = out_dir.clone();
    let run = move || -> picogk::Result<()> {
        let pipe = build_beam_pipe()?;

        // Export the final "pipe" object for headless workflows.
        pipe.vox_pipe
            .as_mesh()?
            .save_stl(out_dir_for_task.join("Pipe.stl"))?;

        // Viewer flow mirrors the C# example: show inside/outside first, then show the pipe.
        if let Ok(viewer) = Library::viewer() {
            let clr = |hex: &str| ColorFloat::from_hex(hex).expect("valid hex");
            viewer.set_group_material(1, clr("0000FFAA"), 0.5, 0.5);
            viewer.set_group_material(2, clr("AA"), 1.0, 0.2);

            viewer.add_voxels(&pipe.vox_inside, 1);
            viewer.add_voxels(&pipe.vox_outside, 2);

            let stage_wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_STAGE_WAIT_SECS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1.0);
            std::thread::sleep(std::time::Duration::from_secs_f32(stage_wait_secs));

            viewer.remove_all_objects();
            viewer.add_voxels(&pipe.vox_pipe, 2);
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
            run().expect("chapter 13 run");
            if !keep_open {
                std::thread::sleep(std::time::Duration::from_secs_f32(wait_secs));
            }
        },
        Some(&log_dir_str),
        Some("chapter_13_make_beams.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}
