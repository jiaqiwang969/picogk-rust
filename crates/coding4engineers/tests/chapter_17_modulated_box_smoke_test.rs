use coding4engineers::chapter17::modulated_box::build_chapter_17_modulated_box;
use picogk::Library;

#[test]
fn chapter_17_modulated_box_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_17_modulated_box");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let n: usize = 32;
    let scene = build_chapter_17_modulated_box(n, n).expect("build scene");

    // We add all face vertices up-front (like the C# tutorial). Edge stitching only changes the
    // index grid, leaving some vertices unused in the mesh's vertex array.
    assert_eq!(scene.mesh.vertex_count(), 6 * n * n);
    assert_eq!(scene.mesh.triangle_count(), 6 * (n - 1) * (n - 1) * 2);

    let bbox = scene.mesh.bounding_box();
    assert!(bbox.max().z > 1.0, "expected +Z modulation on top face");
    assert!(bbox.min().z < -1.0, "expected -Z modulation on bottom face");

    let out_path = out_dir.join("ModulatedBox.stl");
    scene.mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
