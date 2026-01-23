// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_16/chapter_16.cs` (QuadSubdivision.RunGauss + helpers)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{Mesh, Result};

#[derive(Debug, Clone)]
pub struct VecGrid3 {
    pub size_x: usize,
    pub size_y: usize,
    pub points: Vec<Vector3<f32>>,
}

impl VecGrid3 {
    pub fn idx(&self, x: usize, y: usize) -> usize {
        debug_assert!(x < self.size_x);
        debug_assert!(y < self.size_y);
        x * self.size_y + y
    }

    pub fn get(&self, x: usize, y: usize) -> Vector3<f32> {
        self.points[self.idx(x, y)]
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> &mut Vector3<f32> {
        let idx = self.idx(x, y);
        &mut self.points[idx]
    }
}

fn lerp(a: Vector3<f32>, b: Vector3<f32>, t: f32) -> Vector3<f32> {
    a * (1.0 - t) + b * t
}

/// Bilinear subdivision of a quad (A,B,C,D), matching the C# implementation.
///
/// Note: the names "top/bottom edge" in the original code are conceptual. The function simply
/// interpolates between the edge `A -> B` and the opposite edge `D -> C` for each `tx`, then
/// interpolates between those results for each `ty`.
pub fn subdivide_quad(
    sub_div_x: usize,
    sub_div_y: usize,
    a: Vector3<f32>,
    b: Vector3<f32>,
    c: Vector3<f32>,
    d: Vector3<f32>,
) -> VecGrid3 {
    let mut grid = VecGrid3 {
        size_x: sub_div_x,
        size_y: sub_div_y,
        points: vec![Vector3::zeros(); sub_div_x * sub_div_y],
    };

    for i in 0..sub_div_x {
        for j in 0..sub_div_y {
            let tx = i as f32 / (sub_div_x - 1) as f32;
            let ty = j as f32 / (sub_div_y - 1) as f32;

            let top_edge = lerp(a, b, tx);
            let bottom_edge = lerp(d, c, tx);
            *grid.get_mut(i, j) = lerp(top_edge, bottom_edge, ty);
        }
    }

    grid
}

pub fn gauss_distribution_2d(x: f32, y: f32, sigma_x: f32, sigma_y: f32) -> f32 {
    let exp_x = (x - 0.5).powi(2) / (2.0 * sigma_x.powi(2));
    let exp_y = (y - 0.5).powi(2) / (2.0 * sigma_y.powi(2));
    (-(exp_x + exp_y)).exp()
}

pub fn modulate_grid_gaussian(
    grid: &mut VecGrid3,
    normal: Vector3<f32>,
    sigma_x: f32,
    sigma_y: f32,
    amplitude_mm: f32,
) {
    let n_x = grid.size_x;
    let n_y = grid.size_y;

    // Intentionally do not modulate edges (C# behavior).
    for x in 1..(n_x - 1) {
        for y in 1..(n_y - 1) {
            let tx = x as f32 / (n_x - 1) as f32;
            let ty = y as f32 / (n_y - 1) as f32;
            let g = gauss_distribution_2d(tx, ty, sigma_x, sigma_y);
            *grid.get_mut(x, y) += normal * g * amplitude_mm;
        }
    }
}

pub fn store_grid_vertices(mesh: &mut Mesh, grid: &VecGrid3) -> Vec<i32> {
    let mut indices = vec![0i32; grid.size_x * grid.size_y];
    for x in 0..grid.size_x {
        for y in 0..grid.size_y {
            indices[grid.idx(x, y)] = mesh.add_vertex(grid.get(x, y));
        }
    }
    indices
}

pub fn add_grid_quads_to_mesh(
    mesh: &mut Mesh,
    vertex_indices: &[i32],
    size_x: usize,
    size_y: usize,
) {
    let idx = |x: usize, y: usize| -> usize { x * size_y + y };

    for x in 0..(size_x - 1) {
        for y in 0..(size_y - 1) {
            let n0 = vertex_indices[idx(x, y)];
            let n1 = vertex_indices[idx(x, y + 1)];
            let n2 = vertex_indices[idx(x + 1, y + 1)];
            let n3 = vertex_indices[idx(x + 1, y)];

            // Port of: `msh.AddQuad(n0, n3, n2, n1);`
            mesh.add_quad(n0, n3, n2, n1, false);
        }
    }
}

pub struct QuadSubdivisionGauss {
    pub quad: [Vector3<f32>; 4],
    pub normal: Vector3<f32>,
    pub grid: VecGrid3,
    pub base_mesh: Mesh,
    pub subdiv_mesh: Mesh,
}

/// Port of `QuadSubdivision.RunGauss()`.
pub fn build_quad_subdivision_gauss(
    sub_div_x: usize,
    sub_div_y: usize,
) -> Result<QuadSubdivisionGauss> {
    let quad = [
        Vector3::new(-50.0, -50.0, 0.0), // bottom-left
        Vector3::new(50.0, -50.0, 0.0),  // bottom-right
        Vector3::new(50.0, 50.0, 0.0),   // top-right
        Vector3::new(-50.0, 50.0, 0.0),  // top-left
    ];

    let mut base_mesh = Mesh::new()?;
    base_mesh.add_quad_vertices(quad[0], quad[1], quad[2], quad[3], false);

    let normal = (quad[1] - quad[0]).cross(&(quad[2] - quad[0]));
    let normal = if normal.norm() > 1e-6 {
        normal.normalize()
    } else {
        Vector3::new(0.0, 0.0, 1.0)
    };

    let mut grid = subdivide_quad(sub_div_x, sub_div_y, quad[0], quad[1], quad[2], quad[3]);
    modulate_grid_gaussian(&mut grid, normal, 0.15, 0.15, 50.0);

    let mut subdiv_mesh = Mesh::new()?;
    let vertex_indices = store_grid_vertices(&mut subdiv_mesh, &grid);
    add_grid_quads_to_mesh(&mut subdiv_mesh, &vertex_indices, grid.size_x, grid.size_y);

    Ok(QuadSubdivisionGauss {
        quad,
        normal,
        grid,
        base_mesh,
        subdiv_mesh,
    })
}

pub struct QuadSubdivisionSimple {
    pub quad: [Vector3<f32>; 4],
    pub grid: VecGrid3,
    pub base_mesh: Mesh,
    pub subdiv_mesh: Mesh,
}

/// Port of `QuadSubdivision.RunSimple()`.
///
/// The original C# example uses the grid points as markers; we additionally generate the
/// subdivided mesh so the headless Rust example can export an STL.
pub fn build_quad_subdivision_simple(
    sub_div_x: usize,
    sub_div_y: usize,
) -> Result<QuadSubdivisionSimple> {
    let quad = [
        Vector3::new(-50.0, -50.0, 0.0), // bottom-left
        Vector3::new(50.0, -50.0, 0.0),  // bottom-right
        Vector3::new(50.0, 50.0, 0.0),   // top-right
        Vector3::new(-50.0, 50.0, 0.0),  // top-left
    ];

    let mut base_mesh = Mesh::new()?;
    base_mesh.add_quad_vertices(quad[0], quad[1], quad[2], quad[3], false);

    let grid = subdivide_quad(sub_div_x, sub_div_y, quad[0], quad[1], quad[2], quad[3]);

    let mut subdiv_mesh = Mesh::new()?;
    let vertex_indices = store_grid_vertices(&mut subdiv_mesh, &grid);
    add_grid_quads_to_mesh(&mut subdiv_mesh, &vertex_indices, grid.size_x, grid.size_y);

    Ok(QuadSubdivisionSimple {
        quad,
        grid,
        base_mesh,
        subdiv_mesh,
    })
}
