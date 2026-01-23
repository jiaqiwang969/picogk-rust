#[test]
fn rover_wheel_fast_generates_non_empty_stl() -> picogk::Result<()> {
    let _lib = picogk::Library::init(3.0)?;

    let vox = rover_wheel::wheels::wheel_02::vox_construct(true)?;
    assert!(!vox.bounding_box().is_empty(), "expected non-empty voxels");

    let stl_path = std::env::temp_dir().join(format!(
        "rover_wheel_smoke_{}_{}.stl",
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
