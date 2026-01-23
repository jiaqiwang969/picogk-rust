use coding4engineers::chapter14::lattice_painting::build_lattice_painting;
use picogk::Library;

#[test]
fn chapter_14_lattice_painting_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_14_lattice_painting");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let vox = build_lattice_painting().expect("build lattice painting");
    let (vol, _bbox) = vox.calculate_properties();
    assert!(vol > 0.0, "volume should be > 0");

    let out_path = out_dir.join("LatticePainting.stl");
    vox.as_mesh()
        .expect("as mesh")
        .save_stl(&out_path)
        .expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
