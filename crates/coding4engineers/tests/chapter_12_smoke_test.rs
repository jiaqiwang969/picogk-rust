use coding4engineers::chapter10::fixtures::ProgressReporterSilent;
use coding4engineers::chapter12::fixture_maker::*;
use nalgebra::{Vector2, Vector3};
use picogk::{Library, Voxels};

#[test]
fn chapter_12_fixture_maker_generates_non_empty_stl() {
    let _lib = Library::init(2.0).expect("init");

    let out_dir = std::path::PathBuf::from("target/coding4engineers_tests/chapter_12");
    std::fs::create_dir_all(&out_dir).expect("create out dir");

    let plate = BasePlate::new(Vector2::new(300.0, 200.0), 20.0, 8.0);

    let vox_small = Voxels::sphere(Vector3::zeros(), 3.0).expect("sphere");
    let mesh_small = vox_small.as_mesh().expect("as mesh");
    let mesh_object = mesh_small
        .create_transformed(Vector3::new(6.0, 6.0, 6.0), Vector3::zeros())
        .expect("transform");

    let object = Object::new(&mesh_object, 10.0, 15.0, 10.0, 25.0).expect("object");
    let fixture = Fixture::new(&plate, &object, &ProgressReporterSilent).expect("fixture");

    let (vol, _bbox) = fixture.voxels().calculate_properties();
    assert!(vol > 0.0, "fixture volume should be > 0");

    let out_path = out_dir.join("Fixture.stl");
    fixture
        .voxels()
        .as_mesh()
        .expect("as mesh")
        .save_stl(&out_path)
        .expect("save stl");

    let meta = std::fs::metadata(&out_path).expect("metadata");
    assert!(meta.len() > 0, "STL should be non-empty");
}
