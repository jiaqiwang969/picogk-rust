// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs` (BoxShape.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{ColorFloat, Mesh, PolyLine, Result};

pub struct BoxShapeScene {
    pub mesh: Mesh,
    pub outline: PolyLine,
}

/// Build the Chapter 15 "BoxShape" mesh and a helper polyline that indicates winding/edges.
pub fn build_box_shape() -> Result<BoxShapeScene> {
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

    // Same quad order as in the C# example.
    mesh.add_quad(idx[3], idx[2], idx[1], idx[0], false);
    mesh.add_quad(idx[4], idx[5], idx[6], idx[7], false);
    mesh.add_quad(idx[1], idx[5], idx[4], idx[0], false);
    mesh.add_quad(idx[7], idx[6], idx[2], idx[3], false);
    mesh.add_quad(idx[4], idx[7], idx[3], idx[0], false);
    mesh.add_quad(idx[2], idx[6], idx[5], idx[1], false);

    let mut outline = PolyLine::new(ColorFloat::from_hex("FF0000").expect("valid hex"))?;
    outline.add_vertex(vertices[0]);
    outline.add_vertex(vertices[3]);
    outline.add_arrow(2.0, None);
    outline.add_vertex(vertices[2]);
    outline.add_arrow(2.0, None);
    outline.add_vertex(vertices[1]);
    outline.add_arrow(2.0, None);
    outline.add_vertex(vertices[0]);
    outline.add_arrow(2.0, None);

    Ok(BoxShapeScene { mesh, outline })
}
