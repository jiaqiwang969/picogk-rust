use coding4engineers::chapter08::random_lattice::build_chapter_08_random_lattice;
use picogk::Library;

#[test]
fn chapter_08_random_lattice_generates_non_empty_outputs() {
    // This chapter uses thin 1mm beams; use a finer voxel size to avoid vanishing geometry.
    let _lib = Library::init(0.5).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_08");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let scene = build_chapter_08_random_lattice(1, 100).expect("build scene");
    let (vol, _bbox) = scene.voxels.calculate_properties();
    assert!(vol > 0.0, "expected non-empty intersection result");

    let out_stl = out_dir.join("RandomLatticeIntersectSphere.stl");
    scene
        .voxels
        .as_mesh()
        .expect("as mesh")
        .save_stl(&out_stl)
        .expect("save stl");
    assert!(std::fs::metadata(&out_stl).expect("metadata").len() > 0);

    let out_vdb = out_dir.join("RandomLatticeIntersectSphere.vdb");
    scene.voxels.save_vdb(&out_vdb).expect("save vdb");
    assert!(std::fs::metadata(&out_vdb).expect("metadata").len() > 0);
}
