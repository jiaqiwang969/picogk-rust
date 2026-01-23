use std::path::PathBuf;

use helix_heatx::HelixHeatX;

fn repo_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` points to `.../PicoGK/crates/helix-heatx`.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("helix-heatx crate has a parent directory")
        .parent()
        .expect("crates has a parent directory")
        .to_path_buf()
}

fn default_output_dir() -> PathBuf {
    repo_root().join("output").join("helix-heatx")
}

fn main() -> picogk::Result<()> {
    let mut voxel_size_mm: f32 = 0.5;
    let mut out_dir = default_output_dir();
    let mut keep_open = false;
    let mut no_viewer = false;
    let mut fast = false;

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
                out_dir = PathBuf::from(args.next().ok_or_else(|| {
                    picogk::Error::InvalidParameter("--output needs a value".into())
                })?);
            }
            "--keep-open" => keep_open = true,
            "--no-viewer" => no_viewer = true,
            "--fast" => fast = true,
            "--help" | "-h" => {
                eprintln!("helix-heatx (Rust port)");
                eprintln!();
                eprintln!("Usage:");
                eprintln!("  helix-heatx [--voxel-size <mm>] [--output <dir>] [--fast] [--no-viewer] [--keep-open]");
                return Ok(());
            }
            other => {
                return Err(picogk::Error::InvalidParameter(format!(
                    "Unknown argument: {other}"
                )));
            }
        }
    }

    std::fs::create_dir_all(&out_dir)?;

    if no_viewer {
        let _lib = picogk::Library::init(voxel_size_mm)?;
        let mut hx = HelixHeatX::new_default()?;
        if fast {
            hx.set_sample_step_mm(0.05);
            hx.set_spline_samples(100);
        }
        let vox = hx.vox_construct(None)?;
        let stl_path = out_dir.join("HelixHeatX.stl");
        vox.as_mesh()?.save_stl(stl_path)?;
        return Ok(());
    }

    // Viewer mode (matches the upstream “Task” entrypoint pattern).
    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.2);

    let root = repo_root();
    let lights_file = root.join("ViewerEnvironment").join("PicoGKDefaultEnv.zip");
    let log_dir = out_dir.join("viewer");
    std::fs::create_dir_all(&log_dir)?;

    let out_dir_for_task = out_dir.clone();
    let lights_str = lights_file.to_string_lossy().to_string();
    let log_dir_str = log_dir.to_string_lossy().to_string();
    let root_str = root.to_string_lossy().to_string();

    picogk::Library::go(
        voxel_size_mm,
        move || {
            picogk::Library::log("Starting HelixHeatX task.").expect("log");

            let mut hx = HelixHeatX::new_default().expect("create HelixHeatX");
            if fast {
                hx.set_sample_step_mm(0.05);
                hx.set_spline_samples(100);
            }

            let vox = hx
                .vox_construct(Some(&out_dir_for_task))
                .expect("construct voxels");

            let viewer = picogk::Library::viewer().expect("viewer");
            viewer.remove_all_objects();
            shapekernel::sh::preview_voxels(
                vox.duplicate().expect("dup"),
                shapekernel::cp::clr_rock(),
                0.9,
                0.4,
                0.7,
            )
            .expect("preview");

            let stl_path = out_dir_for_task.join("HelixHeatX.stl");
            vox.as_mesh()
                .expect("mesh")
                .save_stl(&stl_path)
                .expect("save stl");

            picogk::Library::log("Finished HelixHeatX task.").expect("log");

            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some(&log_dir_str),
        Some("helix_heatx.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}
