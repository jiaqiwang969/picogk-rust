use coding4engineers::chapter19::implicits::{
    build_chapter_19_gyroid_voxels, build_chapter_19_sphere_voxels,
};
use picogk::Library;

#[test]
fn chapter_19_implicit_sphere_generates_non_empty_outputs() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_19_implicit_sphere");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let vox = build_chapter_19_sphere_voxels(3.0).expect("build voxels");
    let (vol, _bbox) = vox.calculate_properties();
    assert!(vol > 0.0, "expected positive volume");

    let out_stl = out_dir.join("ImplicitSphere.stl");
    vox.as_mesh()
        .expect("as mesh")
        .save_stl(&out_stl)
        .expect("save stl");
    assert!(std::fs::metadata(&out_stl).expect("metadata").len() > 0);

    let out_vdb = out_dir.join("ImplicitSphere.vdb");
    vox.save_vdb(&out_vdb).expect("save vdb");
    assert!(std::fs::metadata(&out_vdb).expect("metadata").len() > 0);
}

#[test]
fn chapter_19_gyroid_lattice_generates_non_empty_outputs() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_19_gyroid");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let vox = build_chapter_19_gyroid_voxels().expect("build voxels");
    let (vol, _bbox) = vox.calculate_properties();
    assert!(vol > 0.0, "expected positive volume");

    let out_stl = out_dir.join("GyroidLattice.stl");
    vox.as_mesh()
        .expect("as mesh")
        .save_stl(&out_stl)
        .expect("save stl");
    assert!(std::fs::metadata(&out_stl).expect("metadata").len() > 0);

    let out_vdb = out_dir.join("GyroidLattice.vdb");
    vox.save_vdb(&out_vdb).expect("save vdb");
    assert!(std::fs::metadata(&out_vdb).expect("metadata").len() > 0);
}
