use coding4engineers::chapter16::quad_subdivision::build_quad_subdivision_image;
use picogk::Library;

#[test]
fn chapter_16_quad_subdivision_image_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_16_quad_subdivision_image");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let scene = build_quad_subdivision_image(64, 64).expect("build scene");
    assert_eq!(
        scene.subdiv_mesh.vertex_count(),
        64 * 64,
        "expected grid vertices"
    );
    assert_eq!(
        scene.subdiv_mesh.triangle_count(),
        (64 - 1) * (64 - 1) * 2,
        "expected grid quads triangulated"
    );

    // Image modulation should push points in +Z.
    let bbox = scene.subdiv_mesh.bounding_box();
    assert!(bbox.max().z > 0.0, "expected positive Z modulation");

    let out_path = out_dir.join("QuadSubdivisionImage.stl");
    scene.subdiv_mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
