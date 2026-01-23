// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_17/chapter_17.cs`.
//
// The original example loads `Assets/Fractal.tga`. This Rust port is self-contained and uses the
// Chapter 16 Mandelbrot generator as a deterministic grayscale image source.

use crate::chapter16::quad_subdivision::generate_mandelbrot_gray;
use nalgebra::{Vector2, Vector3};
use picogk::{Image, ImageGrayScale, Mesh, Result};
use std::cell::Cell;

pub struct ModulatedBoxScene {
    pub mesh: Mesh,
    pub image: ImageGrayScale,
}

pub trait SurfaceModulation {
    /// Query the height value for a surface point (u,v) in [0,1] x [0,1].
    fn height(&self, uv: Vector2<f32>) -> f32;
}

/// A surface modulation that does nothing.
pub struct ModulationNoop;

impl SurfaceModulation for ModulationNoop {
    fn height(&self, _uv: Vector2<f32>) -> f32 {
        0.0
    }
}

/// Random modulation (C#-style sequential RNG).
///
/// Note: This is deterministic by default (fixed seed) to keep tests stable.
pub struct ModulationRandom {
    state: Cell<u32>,
    height: f32,
}

impl ModulationRandom {
    pub fn new(height: f32) -> Self {
        Self::new_with_seed(height, 0x1234_5678)
    }

    pub fn new_with_seed(height: f32, seed: u32) -> Self {
        Self {
            state: Cell::new(seed),
            height,
        }
    }

    fn next_f32_01(&self) -> f32 {
        // A tiny LCG (good enough for a tutorial “random height” modulation).
        let s = self
            .state
            .get()
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        self.state.set(s);
        let v = (s >> 8) as f32 / ((u32::MAX >> 8) as f32);
        v.clamp(0.0, 1.0)
    }
}

impl SurfaceModulation for ModulationRandom {
    fn height(&self, _uv: Vector2<f32>) -> f32 {
        self.next_f32_01() * self.height
    }
}

/// Gaussian bump (peak 1.0 at the center).
pub struct ModulationGauss {
    sigma_u: f32,
    sigma_v: f32,
}

impl ModulationGauss {
    pub fn new(sigma_u: f32, sigma_v: f32) -> Self {
        Self { sigma_u, sigma_v }
    }
}

impl Default for ModulationGauss {
    fn default() -> Self {
        Self::new(0.15, 0.15)
    }
}

impl SurfaceModulation for ModulationGauss {
    fn height(&self, uv: Vector2<f32>) -> f32 {
        let exp_u = (uv.x - 0.5).powi(2) / (2.0 * self.sigma_u.powi(2));
        let exp_v = (uv.y - 0.5).powi(2) / (2.0 * self.sigma_v.powi(2));
        (-(exp_u + exp_v)).exp()
    }
}

/// Reads height information from a supplied PicoGK image.
pub struct ModulationImage<'a> {
    image: &'a dyn Image,
}

impl<'a> ModulationImage<'a> {
    pub fn new(image: &'a dyn Image) -> Self {
        Self { image }
    }
}

impl SurfaceModulation for ModulationImage<'_> {
    fn height(&self, uv: Vector2<f32>) -> f32 {
        if self.image.width() == 0 || self.image.height() == 0 {
            return 0.0;
        }

        let u = uv.x.clamp(0.0, 1.0);
        let v = uv.y.clamp(0.0, 1.0);

        // Mirror X to match the original C# implementation.
        let fx = (self.image.width() as f32 - (u * self.image.width() as f32).round()) as i32;
        let fy = (v * self.image.height() as f32).round() as i32;

        let x = fx.clamp(0, self.image.width().saturating_sub(1) as i32) as usize;
        let y = fy.clamp(0, self.image.height().saturating_sub(1) as i32) as usize;

        self.image.gray_value(x, y)
    }
}

/// Applies scale/offset and optional axis flips to another modulation.
pub struct ModulationTrans<'a> {
    base: &'a dyn SurfaceModulation,
    scale: f32,
    offset: f32,
    flip_u: bool,
    flip_v: bool,
}

impl<'a> ModulationTrans<'a> {
    pub fn new(base: &'a dyn SurfaceModulation) -> Self {
        Self {
            base,
            scale: 1.0,
            offset: 0.0,
            flip_u: false,
            flip_v: false,
        }
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    #[allow(dead_code)]
    pub fn with_offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    #[allow(dead_code)]
    pub fn with_flip_u(mut self, flip_u: bool) -> Self {
        self.flip_u = flip_u;
        self
    }

    #[allow(dead_code)]
    pub fn with_flip_v(mut self, flip_v: bool) -> Self {
        self.flip_v = flip_v;
        self
    }
}

impl SurfaceModulation for ModulationTrans<'_> {
    fn height(&self, mut uv: Vector2<f32>) -> f32 {
        if self.flip_u {
            uv.x = 1.0 - uv.x;
        }
        if self.flip_v {
            uv.y = 1.0 - uv.y;
        }
        self.base.height(uv) * self.scale + self.offset
    }
}

#[derive(Debug, Clone)]
struct Face {
    bl: Vector3<f32>,
    br: Vector3<f32>,
    tl: Vector3<f32>,
    tr: Vector3<f32>,
    n: Vector3<f32>,
}

impl Face {
    fn new(
        bottom_right: Vector3<f32>,
        bottom_left: Vector3<f32>,
        top_left: Vector3<f32>,
        top_right: Vector3<f32>,
    ) -> Self {
        let u = bottom_right - bottom_left;
        let v = top_right - bottom_right;
        let n = u.cross(&v).normalize();

        Self {
            bl: bottom_left,
            br: bottom_right,
            tl: top_left,
            tr: top_right,
            n,
        }
    }
}

struct Grid {
    u_count: usize,
    v_count: usize,
    idx: Vec<i32>,
}

impl Grid {
    fn new(
        face: &Face,
        mesh: &mut Mesh,
        mut subdiv_u: usize,
        mut subdiv_v: usize,
        modulation: &dyn SurfaceModulation,
    ) -> Self {
        if subdiv_u < 2 {
            subdiv_u = 2;
        }
        if subdiv_v < 2 {
            subdiv_v = 2;
        }

        let mut idx = vec![0i32; subdiv_u * subdiv_v];

        let lerp = |a: Vector3<f32>, b: Vector3<f32>, t: f32| a + (b - a) * t;

        for u in 0..subdiv_u {
            for v in 0..subdiv_v {
                let tu = u as f32 / (subdiv_u as f32 - 1.0);
                let tv = v as f32 / (subdiv_v as f32 - 1.0);

                let bottom_edge = lerp(face.bl, face.br, tu);
                let top_edge = lerp(face.tl, face.tr, tu);
                let mut p = lerp(bottom_edge, top_edge, tv);
                p += modulation.height(Vector2::new(tu, tv)) * face.n;

                let n = mesh.add_vertex(p);
                idx[u * subdiv_v + v] = n;
            }
        }

        Self {
            u_count: subdiv_u,
            v_count: subdiv_v,
            idx,
        }
    }

    fn at(&self, u: usize, v: usize) -> i32 {
        self.idx[u * self.v_count + v]
    }

    fn set(&mut self, u: usize, v: usize, val: i32) {
        self.idx[u * self.v_count + v] = val;
    }

    fn bottom_edge(&self) -> Vec<i32> {
        (0..self.u_count)
            .map(|u| self.at(self.u_count - u - 1, 0))
            .collect()
    }

    fn top_edge(&self) -> Vec<i32> {
        (0..self.u_count)
            .map(|u| self.at(u, self.v_count - 1))
            .collect()
    }

    #[allow(dead_code)]
    fn right_edge(&self) -> Vec<i32> {
        (0..self.v_count)
            .map(|v| self.at(self.u_count - 1, v))
            .collect()
    }

    fn left_edge(&self) -> Vec<i32> {
        (0..self.v_count).map(|v| self.at(0, v)).collect()
    }

    fn replace_top_edge(&mut self, edge: &[i32]) {
        assert_eq!(edge.len(), self.u_count);
        for (u, &val) in edge.iter().enumerate() {
            self.set(self.u_count - u - 1, self.v_count - 1, val);
        }
    }

    fn replace_bottom_edge(&mut self, edge: &[i32]) {
        assert_eq!(edge.len(), self.u_count);
        for (u, &val) in edge.iter().enumerate() {
            self.set(u, 0, val);
        }
    }

    fn replace_right_edge(&mut self, edge: &[i32]) {
        assert_eq!(edge.len(), self.v_count);
        for (v, &val) in edge.iter().enumerate() {
            self.set(self.u_count - 1, v, val);
        }
    }

    fn replace_left_edge(&mut self, edge: &[i32]) {
        assert_eq!(edge.len(), self.v_count);
        for (v, &val) in edge.iter().enumerate() {
            self.set(0, self.v_count - v - 1, val);
        }
    }

    fn construct(&self, mesh: &mut Mesh) {
        for u in 0..(self.u_count - 1) {
            for v in 0..(self.v_count - 1) {
                let n0 = self.at(u, v);
                let n1 = self.at(u, v + 1);
                let n2 = self.at(u + 1, v + 1);
                let n3 = self.at(u + 1, v);
                mesh.add_quad(n3, n2, n1, n0, false);
            }
        }
    }
}

/// Build the Chapter 17 demo mesh (a box with different per-face modulations).
pub fn build_chapter_17_modulated_box(
    subdiv_u: usize,
    subdiv_v: usize,
) -> Result<ModulatedBoxScene> {
    // The original code loads `Assets/Fractal.tga`. We generate a deterministic image instead.
    let image = generate_mandelbrot_gray(512, 512, 200);

    let x_img = ModulationImage::new(&image);
    let x_top = ModulationTrans::new(&x_img).with_scale(0.02);
    let x_bottom = ModulationGauss::default();
    let x_left = ModulationRandom::new(0.001);
    let x_right = ModulationNoop;

    // `xBack = xBottom; xFront = xBottom;` in the original example.
    let x_front = &x_bottom;
    let x_back = &x_bottom;

    let mut mesh = Mesh::new()?;

    let vertices = [
        Vector3::new(1.0, -1.0, -1.0),  // 0: Front Bottom-Right
        Vector3::new(-1.0, -1.0, -1.0), // 1: Front Bottom-Left
        Vector3::new(-1.0, -1.0, 1.0),  // 2: Front Top-Left
        Vector3::new(1.0, -1.0, 1.0),   // 3: Front Top-Right
        Vector3::new(-1.0, 1.0, -1.0),  // 4: Back Bottom-Right
        Vector3::new(1.0, 1.0, -1.0),   // 5: Back Bottom-Left
        Vector3::new(1.0, 1.0, 1.0),    // 6: Back Top-Left
        Vector3::new(-1.0, 1.0, 1.0),   // 7: Back Top-Right
    ];

    let face_front = Face::new(vertices[0], vertices[1], vertices[2], vertices[3]);
    let face_back = Face::new(vertices[4], vertices[5], vertices[6], vertices[7]);
    let face_right = Face::new(vertices[5], vertices[0], vertices[3], vertices[6]);
    let face_left = Face::new(vertices[1], vertices[4], vertices[7], vertices[2]);
    let face_top = Face::new(vertices[7], vertices[6], vertices[3], vertices[2]);
    let face_bottom = Face::new(vertices[1], vertices[0], vertices[5], vertices[4]);

    let mut grid_front = Grid::new(&face_front, &mut mesh, subdiv_u, subdiv_v, x_front);
    let mut grid_back = Grid::new(&face_back, &mut mesh, subdiv_u, subdiv_v, x_back);
    let mut grid_right = Grid::new(&face_right, &mut mesh, subdiv_u, subdiv_v, &x_right);
    let mut grid_left = Grid::new(&face_left, &mut mesh, subdiv_u, subdiv_v, &x_left);
    let mut grid_top = Grid::new(&face_top, &mut mesh, subdiv_u, subdiv_v, &x_top);
    let mut grid_bottom = Grid::new(&face_bottom, &mut mesh, subdiv_u, subdiv_v, &x_bottom);

    // Stitch edges exactly like the C# example (note that this leaves unused vertices in `mesh`).
    grid_front.replace_right_edge(&grid_right.left_edge());
    grid_left.replace_right_edge(&grid_front.left_edge());
    grid_back.replace_right_edge(&grid_left.left_edge());
    grid_right.replace_right_edge(&grid_back.left_edge());

    grid_top.replace_top_edge(&grid_front.top_edge());
    grid_top.replace_right_edge(&grid_left.top_edge());
    grid_top.replace_bottom_edge(&grid_back.top_edge());
    grid_top.replace_left_edge(&grid_right.top_edge());

    grid_bottom.replace_top_edge(&grid_back.bottom_edge());
    grid_bottom.replace_right_edge(&grid_left.bottom_edge());
    grid_bottom.replace_bottom_edge(&grid_front.bottom_edge());
    grid_bottom.replace_left_edge(&grid_right.bottom_edge());

    grid_front.construct(&mut mesh);
    grid_back.construct(&mut mesh);
    grid_right.construct(&mut mesh);
    grid_left.construct(&mut mesh);
    grid_top.construct(&mut mesh);
    grid_bottom.construct(&mut mesh);

    Ok(ModulatedBoxScene { mesh, image })
}
