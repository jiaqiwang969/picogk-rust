use coding4engineers::chapter15::boxes_in_circles::build_boxes_in_circles_default;
use picogk::{Library, Mesh};

#[test]
fn chapter_15_boxes_in_circles_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_15_boxes_in_circles");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let meshes = build_boxes_in_circles_default().expect("build meshes");
    assert_eq!(meshes.len(), 30, "expected 30 boxes");

    let mut combined = Mesh::new().expect("mesh new");
    for mesh in &meshes {
        combined.append(mesh).expect("append");
    }

    let out_path = out_dir.join("BoxesInCircles.stl");
    combined.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
