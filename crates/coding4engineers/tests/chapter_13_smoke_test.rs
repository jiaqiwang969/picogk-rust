use coding4engineers::chapter13::make_beams::build_beam_pipe;
use picogk::Library;

#[test]
fn chapter_13_make_beams_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_13");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let pipe = build_beam_pipe().expect("build beam pipe");
    let (vol, _bbox) = pipe.vox_pipe.calculate_properties();
    assert!(vol > 0.0, "pipe volume should be > 0");

    let out_path = out_dir.join("Pipe.stl");
    pipe.vox_pipe
        .as_mesh()
        .expect("as mesh")
        .save_stl(&out_path)
        .expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
