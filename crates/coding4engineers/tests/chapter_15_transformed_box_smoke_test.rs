use coding4engineers::chapter15::transformed_box::build_transformed_box;
use nalgebra::Vector3;
use picogk::Library;

#[test]
fn chapter_15_transformed_box_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_15_transformed_box");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let mesh = build_transformed_box(Vector3::new(10.0, 10.0, 15.0)).expect("build mesh");
    let bbox = mesh.bounding_box();
    let size = bbox.size();
    assert!((size.x - 10.0).abs() < 1e-3, "expected x size ~10mm");
    assert!((size.y - 10.0).abs() < 1e-3, "expected y size ~10mm");
    assert!((size.z - 15.0).abs() < 1e-3, "expected z size ~15mm");

    let out_path = out_dir.join("TransformedBox.stl");
    mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
