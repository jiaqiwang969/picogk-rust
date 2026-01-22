// SPDX-License-Identifier: CC0-1.0
//
// This example code file is released to the public under Creative Commons CC0.
// See https://creativecommons.org/publicdomain/zero/1.0/legalcode
//
// To the extent possible under law, LEAP 71 has waived all copyright and
// related or neighboring rights to this example code.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
// OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("quasi-crystals crate is expected under <repo>/crates/quasi-crystals")
        .to_path_buf()
}

fn default_demo_output_dir() -> PathBuf {
    repo_root()
        .join("crates")
        .join("shapekernel")
        .join("output")
        .join("demo")
}

pub fn run_viewer_task(
    log_subdir: &str,
    log_file_name: &str,
    task: impl FnOnce() + Send + 'static,
) -> picogk::Result<()> {
    let keep_open = std::env::args().any(|a| a == "--keep-open");
    let wait_secs: f32 = std::env::var("SHAPE_KERNEL_VIEWER_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3.0);

    let root = repo_root();
    let lights_file = root.join("ViewerEnvironment").join("PicoGKDefaultEnv.zip");

    let log_dir = default_demo_output_dir().join("viewer").join(log_subdir);
    std::fs::create_dir_all(&log_dir)?;

    let log_dir_str = log_dir.to_string_lossy().to_string();
    let root_str = root.to_string_lossy().to_string();
    let lights_str = lights_file.to_string_lossy().to_string();

    // Matches the demo runner default.
    let voxel_size_mm = 0.5_f32;
    picogk::Library::go(
        voxel_size_mm,
        move || {
            task();
            if !keep_open {
                shapekernel::uf::wait(wait_secs);
            }
        },
        Some(&log_dir_str),
        Some(log_file_name),
        Some(&root_str),
        Some(&lights_str),
        !keep_open,
    )
}
