// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_12/chapter_12.cs` (FixtureMakerApp example).
//
// This example is kept self-contained: instead of loading `Teapot.stl` from the upstream PicoGK
// repo, we generate a simple closed mesh from voxels (sphere -> mesh) and use it as the object.

use coding4engineers::chapter10::fixtures::{
    ProgressReporter, ProgressReporterActive, ProgressReporterSilent,
};
use coding4engineers::chapter12::fixture_maker::*;
use nalgebra::{Vector2, Vector3};
use picogk::{Library, Voxels};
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
    let out_dir = out_dir.unwrap_or_else(|| root.join("output/coding4engineers/chapter_12"));
    std::fs::create_dir_all(&out_dir)?;

    let out_dir_for_task = out_dir.clone();
    let run = move |progress: &dyn ProgressReporter| -> picogk::Result<()> {
        let plate = BasePlate::new(Vector2::new(300.0, 200.0), 20.0, 8.0);

        // Equivalent to the C# example's STL load + scaling.
        let vox_small = Voxels::sphere(Vector3::zeros(), 3.0)?;
        let mesh_small = vox_small.as_mesh()?;
        let mesh_object =
            mesh_small.create_transformed(Vector3::new(6.0, 6.0, 6.0), Vector3::zeros())?;

        // Chapter 12 adds object tolerance + small-feature elimination (defaults used here).
        let object = Object::new(&mesh_object, 10.0, 15.0, 10.0, 25.0)?;
        let fixture = Fixture::new(&plate, &object, progress)?;

        fixture
            .voxels()
            .as_mesh()?
            .save_stl(out_dir_for_task.join("Fixture.stl"))?;
        Ok(())
    };

    if no_viewer {
        let _lib = Library::init(voxel_size_mm)?;
        run(&ProgressReporterSilent)?;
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
            run(&ProgressReporterActive).expect("chapter 12 run");
            if !keep_open {
                std::thread::sleep(std::time::Duration::from_secs_f32(wait_secs));
            }
        },
        Some(&log_dir_str),
        Some("chapter_12_fixture_maker.log"),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}
