use coding4engineers::chapter16::quad_subdivision::build_quad_subdivision_gauss;
use picogk::Library;

#[test]
fn chapter_16_quad_subdivision_gauss_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_16_quad_subdivision_gauss");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let scene = build_quad_subdivision_gauss(30, 30).expect("build scene");
    assert_eq!(
        scene.subdiv_mesh.vertex_count(),
        30 * 30,
        "expected grid vertices"
    );
    assert_eq!(
        scene.subdiv_mesh.triangle_count(),
        (30 - 1) * (30 - 1) * 2,
        "expected grid quads triangulated"
    );

    // Should bulge in +Z after Gaussian modulation.
    let bbox = scene.subdiv_mesh.bounding_box();
    assert!(bbox.max().z > 0.0, "expected positive Z bump");

    let out_path = out_dir.join("QuadSubdivisionGauss.stl");
    scene.subdiv_mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
