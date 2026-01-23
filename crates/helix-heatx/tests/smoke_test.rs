use helix_heatx::HelixHeatX;

#[test]
fn helix_heatx_fast_generates_non_empty_stl() -> picogk::Result<()> {
    // Keep the voxel size consistent within this test binary (PicoGK init is process-global).
    // Coarser voxels + fewer samples keep this test reasonably fast while still validating the
    // full pipeline (construct -> mesh -> STL).
    let _lib = picogk::Library::init(2.0)?;

    let mut hx = HelixHeatX::new_default()?;
    hx.set_sample_step_mm(0.5);
    hx.set_spline_samples(50);

    let vox = hx.vox_construct(None)?;
    assert!(!vox.bounding_box().is_empty(), "expected non-empty voxels");

    let stl_path = std::env::temp_dir().join(format!(
        "helix_heatx_smoke_{}_{}.stl",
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
