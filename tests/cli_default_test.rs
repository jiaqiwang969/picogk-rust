#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{CliIo, Library, TempFolder, Voxels};

#[test]
fn save_cli_file_default_writes_readable_cli() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    let vox = Voxels::sphere(Vector3::zeros(), 10.0)?;

    let tmp = TempFolder::new()?;
    let path = tmp.path().join("sphere_default.cli");

    vox.save_cli_file_default(&path)?;

    let parsed = CliIo::slices_from_cli_file(&path)?;
    assert!(parsed.slices.count() > 0);
    Ok(())
}
