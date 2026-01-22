#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

#[test]
fn mesh_builder_reuses_vertices_for_base_box() -> picogk::Result<()> {
    // Many unit tests initialize PicoGK; keep the voxel size consistent.
    let _lib = Library::init(0.5)?;

    let bx = BaseBox::new(LocalFrame::new(), 10.0, 20.0, 30.0);
    let mesh = bx.msh_construct()?;

    let tri = mesh.triangle_count();
    let vtx = mesh.vertex_count();
    assert!(tri > 0);

    // Without vertex reuse we'd have exactly 3 vertices per triangle.
    assert!(
        vtx < tri * 3,
        "expected vertex reuse, got vtx={vtx} tri={tri}"
    );
    Ok(())
}

#[test]
fn mesh_apply_transformation_preserves_topology_counts() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let bx = BaseBox::new(LocalFrame::new(), 10.0, 20.0, 30.0);
    let mesh = bx.msh_construct()?;

    let mesh2 = shapekernel::utils::mesh_utility::mesh_apply_transformation(&mesh, |p| {
        p + Vector3::new(1.0, 2.0, 3.0)
    })?;

    assert_eq!(mesh.vertex_count(), mesh2.vertex_count());
    assert_eq!(mesh.triangle_count(), mesh2.triangle_count());
    Ok(())
}
