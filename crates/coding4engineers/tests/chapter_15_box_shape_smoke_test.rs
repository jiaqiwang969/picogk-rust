use coding4engineers::chapter15::box_shape::build_box_shape;
use picogk::Library;

#[test]
fn chapter_15_box_shape_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_15_box_shape");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let scene = build_box_shape().expect("build scene");
    assert_eq!(scene.mesh.vertex_count(), 8, "expected 8 vertices");
    assert_eq!(scene.mesh.triangle_count(), 12, "expected 12 triangles");

    let out_path = out_dir.join("BoxShape.stl");
    scene.mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
