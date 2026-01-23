use nalgebra::Vector3;
use picogk::{Mesh, Result, Triangle};

/// Apply an arbitrary vertex mapping function to a mesh.
///
/// This is a small helper to mimic the upstream C# `MeshUtility.mshApplyTransformation`.
pub fn mesh_apply_transformation(
    mesh: &Mesh,
    trafo: &dyn Fn(Vector3<f32>) -> Vector3<f32>,
) -> Result<Mesh> {
    let mut out = Mesh::new()?;

    for i in 0..mesh.triangle_count() {
        let (a, b, c) = mesh.get_triangle_vertices(i)?;

        let a = trafo(a);
        let b = trafo(b);
        let c = trafo(c);

        let v0 = out.add_vertex(a);
        let v1 = out.add_vertex(b);
        let v2 = out.add_vertex(c);
        out.add_triangle(Triangle::new(v0, v1, v2));
    }

    Ok(out)
}
