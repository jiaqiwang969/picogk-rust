use coding4engineers::chapter18::base_cylinder::build_chapter_18_base_cylinder_sine_wave_uv;
use picogk::Library;

#[test]
fn chapter_18_base_cylinder_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir =
        std::path::PathBuf::from("target/coding4engineers_tests/chapter_18_base_cylinder");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let scene = build_chapter_18_base_cylinder_sine_wave_uv().expect("build scene");
    assert!(scene.mesh.vertex_count() > 0);
    assert!(scene.mesh.triangle_count() > 0);

    // `msh_construct` should follow the same counting scheme as the C# reference:
    // 2 centers + (subdiv_v + 1) rings of subdiv_u vertices.
    let expected_vertices = 2 + scene.subdiv_u * (scene.subdiv_v + 1);
    let expected_triangles = 2 * scene.subdiv_u * (scene.subdiv_v + 1);
    assert_eq!(scene.mesh.vertex_count(), expected_vertices);
    assert_eq!(scene.mesh.triangle_count(), expected_triangles);

    let out_path = out_dir.join("BaseCylinderSineWaveUV.stl");
    scene.mesh.save_stl(&out_path).expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
