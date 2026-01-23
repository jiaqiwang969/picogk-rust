use coding4engineers::chapter15::box_pyramid::build_box_pyramid;
use picogk::Library;

#[test]
fn chapter_15_box_pyramid_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_15_box_pyramid");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let mesh = build_box_pyramid().expect("build mesh");
    assert_eq!(mesh.vertex_count(), 9, "expected 9 vertices");
    assert_eq!(mesh.triangle_count(), 14, "expected 14 triangles");

    let out_path = out_dir.join("BoxPyramid.stl");
    mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
