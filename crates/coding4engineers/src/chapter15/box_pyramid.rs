// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs` (BoxPyramid.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{Mesh, Result};

/// Build the Chapter 15 "BoxPyramid" mesh (a box without a top, capped by a small pyramid).
pub fn build_box_pyramid() -> Result<Mesh> {
    let vertices = [
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(10.0, 0.0, 0.0),
        Vector3::new(10.0, 10.0, 0.0),
        Vector3::new(0.0, 10.0, 0.0),
        Vector3::new(0.0, 0.0, 15.0),
        Vector3::new(10.0, 0.0, 15.0),
        Vector3::new(10.0, 10.0, 15.0),
        Vector3::new(0.0, 10.0, 15.0),
    ];

    let mut mesh = Mesh::new()?;
    let idx = mesh.add_vertices(vertices);

    // Same quad order as in the C# example (top is skipped).
    mesh.add_quad(idx[3], idx[2], idx[1], idx[0], false);
    mesh.add_quad(idx[1], idx[5], idx[4], idx[0], false);
    mesh.add_quad(idx[7], idx[6], idx[2], idx[3], false);
    mesh.add_quad(idx[4], idx[7], idx[3], idx[0], false);
    mesh.add_quad(idx[2], idx[6], idx[5], idx[1], false);

    // Mid point of the top face (average of 4 top vertices), then lift by 5mm.
    let mut mid = (vertices[4] + vertices[5] + vertices[6] + vertices[7]) / 4.0;
    mid.z += 5.0;
    let mid_idx = mesh.add_vertex(mid);

    // Create 4 triangles to cap the top edges.
    mesh.add_triangle_indices(idx[4], idx[5], mid_idx);
    mesh.add_triangle_indices(idx[5], idx[6], mid_idx);
    mesh.add_triangle_indices(idx[6], idx[7], mid_idx);
    mesh.add_triangle_indices(idx[7], idx[4], mid_idx);

    Ok(mesh)
}
