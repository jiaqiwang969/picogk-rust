use std::collections::HashMap;

use nalgebra::Vector3;
use picogk::{Mesh, Triangle};

fn canonical_bits(v: f32) -> u32 {
    // Treat -0.0 and 0.0 as the same key.
    let v = if v == 0.0 { 0.0 } else { v };
    v.to_bits()
}

fn key(pos: Vector3<f32>) -> [u32; 3] {
    [
        canonical_bits(pos.x),
        canonical_bits(pos.y),
        canonical_bits(pos.z),
    ]
}

/// Mesh builder that reuses vertices when positions are exactly identical.
///
/// This is a lightweight performance helper for ShapeKernel mesh generators, which often
/// emit the same vertex positions repeatedly (e.g. quads emitted as two triangles).
pub struct MeshBuilder {
    mesh: Mesh,
    vertex_map: HashMap<[u32; 3], i32>,
}

impl MeshBuilder {
    pub fn new() -> picogk::Result<Self> {
        Ok(Self {
            mesh: Mesh::new()?,
            vertex_map: HashMap::new(),
        })
    }

    pub fn into_mesh(self) -> Mesh {
        self.mesh
    }

    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    pub fn mesh_mut(&mut self) -> &mut Mesh {
        &mut self.mesh
    }

    /// Add a vertex if it doesn't exist yet; returns its index.
    pub fn add_vertex(&mut self, pos: Vector3<f32>) -> i32 {
        let k = key(pos);
        if let Some(&idx) = self.vertex_map.get(&k) {
            return idx;
        }
        let idx = self.mesh.add_vertex(pos);
        self.vertex_map.insert(k, idx);
        idx
    }

    /// Add a triangle (positions) with vertex reuse.
    pub fn add_triangle_vertices(
        &mut self,
        a: Vector3<f32>,
        b: Vector3<f32>,
        c: Vector3<f32>,
    ) -> i32 {
        let v0 = self.add_vertex(a);
        let v1 = self.add_vertex(b);
        let v2 = self.add_vertex(c);
        self.mesh.add_triangle(Triangle::new(v0, v1, v2))
    }

    /// Add a quad (two triangles) with vertex reuse.
    pub fn add_quad_vertices(
        &mut self,
        v0: Vector3<f32>,
        v1: Vector3<f32>,
        v2: Vector3<f32>,
        v3: Vector3<f32>,
        flipped: bool,
    ) {
        let n0 = self.add_vertex(v0);
        let n1 = self.add_vertex(v1);
        let n2 = self.add_vertex(v2);
        let n3 = self.add_vertex(v3);
        self.mesh.add_quad(n0, n1, n2, n3, flipped);
    }

    pub fn vertex_count(&self) -> usize {
        self.mesh.vertex_count()
    }

    pub fn triangle_count(&self) -> usize {
        self.mesh.triangle_count()
    }
}
