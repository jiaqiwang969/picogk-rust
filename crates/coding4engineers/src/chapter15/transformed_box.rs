// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs` (BaseBox + ShowTransformedBox)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::{Matrix4, Point3, Vector3};
use picogk::{Mesh, Result};

pub struct BaseBox {
    pub transform: Matrix4<f32>,
}

impl BaseBox {
    pub fn new() -> Self {
        Self {
            transform: Matrix4::identity(),
        }
    }

    pub fn with_size(size_mm: Vector3<f32>) -> Self {
        // The base box is defined in [-1, +1] coordinates, so scaling by size/2 yields
        // the final dimensions in millimeters.
        let half = size_mm * 0.5;
        Self {
            transform: Matrix4::new_nonuniform_scaling(&half),
        }
    }

    pub fn construct(&self) -> Result<Mesh> {
        let base_vertices = [
            Vector3::new(-1.0, -1.0, -1.0),
            Vector3::new(1.0, -1.0, -1.0),
            Vector3::new(1.0, 1.0, -1.0),
            Vector3::new(-1.0, 1.0, -1.0),
            Vector3::new(-1.0, -1.0, 1.0),
            Vector3::new(1.0, -1.0, 1.0),
            Vector3::new(1.0, 1.0, 1.0),
            Vector3::new(-1.0, 1.0, 1.0),
        ];

        let transformed: [Vector3<f32>; 8] =
            base_vertices.map(|v| self.transform.transform_point(&Point3::from(v)).coords);

        let mut mesh = Mesh::new()?;
        let idx = mesh.add_vertices(transformed);

        mesh.add_quad(idx[3], idx[2], idx[1], idx[0], false);
        mesh.add_quad(idx[4], idx[5], idx[6], idx[7], false);
        mesh.add_quad(idx[1], idx[5], idx[4], idx[0], false);
        mesh.add_quad(idx[7], idx[6], idx[2], idx[3], false);
        mesh.add_quad(idx[4], idx[7], idx[3], idx[0], false);
        mesh.add_quad(idx[2], idx[6], idx[5], idx[1], false);

        Ok(mesh)
    }
}

impl Default for BaseBox {
    fn default() -> Self {
        Self::new()
    }
}

pub fn build_transformed_box(size_mm: Vector3<f32>) -> Result<Mesh> {
    BaseBox::with_size(size_mm).construct()
}
