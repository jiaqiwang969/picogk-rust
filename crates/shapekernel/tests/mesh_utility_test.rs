#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{Library, Mesh};
use shapekernel::LocalFrame;

#[test]
fn mesh_translate_mesh_onto_frame_translates_vertices() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let mut mesh = Mesh::new()?;
    mesh.add_triangle_vertices(
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
    );

    let input = LocalFrame::new();
    let output = LocalFrame::with_position(Vector3::new(10.0, 0.0, 0.0));

    let moved =
        shapekernel::utils::mesh_utility::mesh_translate_mesh_onto_frame(&mesh, &input, &output)?;
    let bbox = moved.bounding_box();

    assert!((bbox.min().x - 10.0).abs() < 1e-6);
    assert!((bbox.max().x - 11.0).abs() < 1e-6);
    Ok(())
}

#[test]
fn mesh_append_adds_triangles() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let mut a = Mesh::new()?;
    a.add_triangle_vertices(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
    );

    let mut b = Mesh::new()?;
    b.add_triangle_vertices(
        Vector3::new(0.0, 0.0, 1.0),
        Vector3::new(1.0, 0.0, 1.0),
        Vector3::new(0.0, 1.0, 1.0),
    );

    shapekernel::utils::mesh_utility::mesh_append(&mut a, &b)?;
    assert_eq!(a.triangle_count(), 2);
    Ok(())
}
