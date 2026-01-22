#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{CliFormat, CliIo, Library, Voxels};

#[test]
fn sh_export_voxels_to_cli_default_is_readable() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/sh_io_out");
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| picogk::Error::OperationFailed(format!("Failed to create output dir: {e}")))?;

    let vox = Voxels::sphere(Vector3::zeros(), 10.0)?;
    let path = out_dir.join("sphere_default.cli");

    shapekernel::sh::export_voxels_to_cli_default(&vox, &path)?;

    let cli = CliIo::slices_from_cli_file(&path)?;
    assert!(cli.slices.count() > 0);
    assert!(!cli.bbox_file.is_empty());
    assert!(cli.units_header > 0.0);
    assert!(cli.layer_count > 0);
    Ok(())
}

#[test]
fn sh_export_voxels_to_cli_custom_is_readable() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/sh_io_out");
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| picogk::Error::OperationFailed(format!("Failed to create output dir: {e}")))?;

    let vox = Voxels::sphere(Vector3::zeros(), 10.0)?;
    let path = out_dir.join("sphere_custom.cli");

    shapekernel::sh::export_voxels_to_cli(&vox, &path, 0.25, CliFormat::UseEmptyFirstLayer, true)?;

    let cli = CliIo::slices_from_cli_file(&path)?;
    assert!(cli.slices.count() > 0);
    Ok(())
}
