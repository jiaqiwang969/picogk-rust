use coding4engineers::chapter14::pressure_vessel::build_pressure_vessel;
use picogk::Library;

#[test]
fn chapter_14_pressure_vessel_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_14");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let parts = build_pressure_vessel().expect("build vessel");
    let (vol, _bbox) = parts.vox_vessel.calculate_properties();
    assert!(vol > 0.0, "vessel volume should be > 0");

    let out_path = out_dir.join("PressureVessel.stl");
    parts
        .vox_vessel
        .as_mesh()
        .expect("as mesh")
        .save_stl(&out_path)
        .expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
