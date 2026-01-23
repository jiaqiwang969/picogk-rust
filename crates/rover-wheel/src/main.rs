use rover_wheel::export::{export_path, ExportKind};
use rover_wheel::wheels;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` points to `.../PicoGK/crates/rover-wheel`.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("rover-wheel crate has a parent directory")
        .parent()
        .expect("crates has a parent directory")
        .to_path_buf()
}

fn default_output_dir() -> PathBuf {
    repo_root().join("output").join("rover-wheel")
}

fn main() -> picogk::Result<()> {
    let mut voxel_size_mm: f32 = 0.5;
    let mut out_dir = default_output_dir();
    let mut keep_open = false;
    let mut no_viewer = false;
    let mut fast = false;
    let mut variant: u32 = 2;
    let mut random = false;
    let mut seed: Option<u64> = None;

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
            "--random" => random = true,
            "--seed" => {
                seed = Some(
                    args.next()
                        .ok_or_else(|| {
                            picogk::Error::InvalidParameter("--seed needs a value".into())
                        })?
                        .parse()
                        .map_err(|_| picogk::Error::InvalidParameter("invalid --seed".into()))?,
                );
            }
            "--variant" => {
                variant = args
                    .next()
                    .ok_or_else(|| {
                        picogk::Error::InvalidParameter("--variant needs a value".into())
                    })?
                    .parse()
                    .map_err(|_| picogk::Error::InvalidParameter("invalid --variant".into()))?;
            }
            "--help" | "-h" => {
                eprintln!("rover-wheel (Rust port)");
                eprintln!();
                eprintln!("Usage:");
                eprintln!("  rover-wheel [--variant <1|2|3|4> | --random [--seed <u64>]] [--voxel-size <mm>] [--output <dir>] [--fast] [--no-viewer] [--keep-open]");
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

    let seed = if random {
        seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64
        })
    } else {
        seed.unwrap_or(0)
    };

    if no_viewer {
        let _lib = picogk::Library::init(voxel_size_mm)?;
        let (vox, name) = build_wheel(random, seed, variant, fast)?;
        let stl_path = export_path(&out_dir, ExportKind::Stl, &name);
        vox.as_mesh()?.save_stl(&stl_path)?;
        return Ok(());
    }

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
            let (vox, name) = build_wheel(random, seed, variant, fast).expect("build wheel");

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

            let stl_path = export_path(&out_dir_for_task, ExportKind::Stl, &name);
            vox.as_mesh()
                .expect("mesh")
                .save_stl(&stl_path)
                .expect("save stl");

            let tga_path =
                export_path(&out_dir_for_task, ExportKind::Tga, &format!("{name}_Final"));
            viewer.request_screen_shot(&tga_path.to_string_lossy());

            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some(&log_dir_str),
        Some("rover_wheel.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}

fn build_variant(variant: u32, fast: bool) -> picogk::Result<picogk::Voxels> {
    match variant {
        1 => wheels::wheel_01::vox_construct(fast),
        2 => wheels::wheel_02::vox_construct(fast),
        3 => wheels::wheel_03::vox_construct(fast),
        4 => wheels::wheel_04::vox_construct(fast),
        _ => Err(picogk::Error::InvalidParameter(format!(
            "Unsupported variant {variant} (expected 1..4)"
        ))),
    }
}

fn build_wheel(
    random: bool,
    seed: u64,
    variant: u32,
    fast: bool,
) -> picogk::Result<(picogk::Voxels, String)> {
    if random {
        let vox = wheels::random_wheel::vox_construct(seed, fast)?;
        Ok((vox, format!("RandomRoverWheel_{seed}")))
    } else {
        let vox = build_variant(variant, fast)?;
        Ok((vox, format!("RoverWheel_{variant:02}")))
    }
}
