use nalgebra::Vector3;

use crate::frames::LocalFrame;
use crate::utils::vec_operations;

/// Create a mesh from a regularly arranged point grid (quad mesh).
pub fn mesh_from_grid(grid: &[Vec<Vector3<f32>>]) -> picogk::Result<picogk::Mesh> {
    let mut mesh = picogk::Mesh::new()?;
    if grid.len() < 2 {
        return Ok(mesh);
    }

    // Add vertices once; connect via indices (avoids vertex explosion).
    let mut index_grid: Vec<Vec<i32>> = Vec::with_capacity(grid.len());
    for row in grid {
        index_grid.push(mesh.add_vertices(row.iter().copied()));
    }

    for i in 1..index_grid.len() {
        let row_prev = &index_grid[i - 1];
        let row = &index_grid[i];
        let cols = row.len().min(row_prev.len());
        if cols < 2 {
            continue;
        }

        for j in 1..cols {
            let n1 = row_prev[j - 1];
            let n2 = row_prev[j];
            let n3 = row[j];
            let n4 = row[j - 1];
            // Match C# winding: (p4,p1,p2) and (p2,p3,p4)
            mesh.add_triangle_indices(n4, n1, n2);
            mesh.add_triangle_indices(n2, n3, n4);
        }
    }

    Ok(mesh)
}

/// Create a mesh from 4 points forming a quad.
pub fn mesh_from_quad(
    p1: Vector3<f32>,
    p2: Vector3<f32>,
    p3: Vector3<f32>,
    p4: Vector3<f32>,
) -> picogk::Result<picogk::Mesh> {
    let mut mesh = picogk::Mesh::new()?;
    add_quad(&mut mesh, p1, p2, p3, p4);
    Ok(mesh)
}

/// Add a quad (two triangles) to an existing mesh.
pub fn add_quad(
    mesh: &mut picogk::Mesh,
    p1: Vector3<f32>,
    p2: Vector3<f32>,
    p3: Vector3<f32>,
    p4: Vector3<f32>,
) {
    mesh.add_triangle_vertices(p4, p1, p2);
    mesh.add_triangle_vertices(p2, p3, p4);
}

/// Create a new mesh by applying a vertex-wise transformation to the input mesh.
pub fn mesh_apply_transformation<F>(mesh: &picogk::Mesh, trafo: F) -> picogk::Result<picogk::Mesh>
where
    F: Fn(Vector3<f32>) -> Vector3<f32>,
{
    let mut out = picogk::Mesh::new()?;
    // Preserve topology: transform vertices once, then reuse triangle indices.
    let mut new_indices: Vec<i32> = Vec::with_capacity(mesh.vertex_count());
    for i in 0..mesh.vertex_count() {
        let v = mesh
            .vertex_at(i)
            .ok_or_else(|| picogk::Error::OperationFailed(format!("Missing vertex {i}")))?;
        new_indices.push(out.add_vertex(trafo(v)));
    }

    for i in 0..mesh.triangle_count() {
        let tri = mesh
            .triangle_at(i)
            .ok_or_else(|| picogk::Error::OperationFailed(format!("Missing triangle {i}")))?;
        let a = new_indices.get(tri.v0 as usize).copied().ok_or_else(|| {
            picogk::Error::OperationFailed("Triangle index out of range".to_string())
        })?;
        let b = new_indices.get(tri.v1 as usize).copied().ok_or_else(|| {
            picogk::Error::OperationFailed("Triangle index out of range".to_string())
        })?;
        let c = new_indices.get(tri.v2 as usize).copied().ok_or_else(|| {
            picogk::Error::OperationFailed("Triangle index out of range".to_string())
        })?;
        out.add_triangle_indices(a, b, c);
    }
    Ok(out)
}

/// Voxelize a transformed version of the input voxel field.
pub fn vox_apply_transformation<F>(vox: &picogk::Voxels, trafo: F) -> picogk::Result<picogk::Voxels>
where
    F: Fn(Vector3<f32>) -> Vector3<f32>,
{
    let mesh = vox.as_mesh()?;
    let mesh = mesh_apply_transformation(&mesh, trafo)?;
    picogk::Voxels::from_mesh(&mesh)
}

/// Translate a mesh from an input frame to an output frame.
///
/// Ported from C# `MeshUtility.mshTranslateMeshOntoFrame`.
pub fn mesh_translate_mesh_onto_frame(
    mesh: &picogk::Mesh,
    input_frame: &LocalFrame,
    output_frame: &LocalFrame,
) -> picogk::Result<picogk::Mesh> {
    mesh_apply_transformation(mesh, |pt| {
        let rel = vec_operations::express_point_in_frame(input_frame, pt);
        vec_operations::translate_point_onto_frame(output_frame, rel)
    })
}

/// Append all triangles from `other` onto `mesh`.
///
/// This is a thin wrapper around `picogk::Mesh::append`, kept for C# parity.
pub fn mesh_append(mesh: &mut picogk::Mesh, other: &picogk::Mesh) -> picogk::Result<()> {
    mesh.append(other)
}
