#[test]
fn random_rover_wheel_fast_generates_non_empty_stl() -> picogk::Result<()> {
    // Coarser voxels keep this test reasonably fast while still validating end-to-end export.
    let _lib = picogk::Library::init(5.0)?;

    let vox = rover_wheel::wheels::random_wheel::vox_construct(0, true)?;
    assert!(!vox.bounding_box().is_empty(), "expected non-empty voxels");

    let stl_path = std::env::temp_dir().join(format!(
        "random_rover_wheel_smoke_{}_{}.stl",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    ));

    vox.as_mesh()?.save_stl(&stl_path)?;
    let bytes = std::fs::metadata(&stl_path)?.len();
    assert!(bytes > 0, "expected STL to be non-empty");
    let _ = std::fs::remove_file(&stl_path);
    Ok(())
}
