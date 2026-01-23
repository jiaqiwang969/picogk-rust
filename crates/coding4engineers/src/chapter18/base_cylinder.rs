// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_18/chapter_18.cs` and helpers.
//
// This chapter introduces:
// - normalized closed 2D contours (Circle, Ellipse),
// - positioning a contour in space via a LocalFrame (OrientedContour),
// - lofting between two contours to create a surface,
// - and a simple (u,v) surface modulation (sine waves).

use nalgebra::{Vector2, Vector3};
use picogk::{Library, Mesh, Result};
use shapekernel::LocalFrame;

pub struct Chapter18BaseCylinderScene {
    pub mesh: Mesh,
    pub subdiv_u: usize,
    pub subdiv_v: usize,
}

/// Normalized, closed 2D contour: `t` is in [0,1], and `t=0` equals `t=1`.
pub trait NormalizedContour2d {
    fn pt_at_t(&self, t: f32) -> (Vector2<f32>, Vector2<f32>);
    fn length(&self) -> f32;
}

pub struct Circle {
    r: f32,
}

impl Circle {
    pub fn new(r: f32) -> Self {
        Self { r }
    }
}

impl NormalizedContour2d for Circle {
    fn pt_at_t(&self, t: f32) -> (Vector2<f32>, Vector2<f32>) {
        let t = t.clamp(0.0, 1.0);
        let a = t * 2.0 * std::f32::consts::PI;
        let pt = Vector2::new(a.cos() * self.r, a.sin() * self.r);
        let n = if pt == Vector2::zeros() {
            Vector2::x()
        } else {
            pt.normalize()
        };
        (pt, n)
    }

    fn length(&self) -> f32 {
        2.0 * std::f32::consts::PI * self.r
    }
}

pub struct Ellipse {
    a: f32,
    b: f32,
    cos_phi: f32,
    sin_phi: f32,
}

impl Ellipse {
    pub fn new(a: f32, b: f32, angle_rad: f32) -> Self {
        Self {
            a,
            b,
            cos_phi: angle_rad.cos(),
            sin_phi: angle_rad.sin(),
        }
    }

    pub fn new_axis_aligned(a: f32, b: f32) -> Self {
        Self::new(a, b, 0.0)
    }
}

impl NormalizedContour2d for Ellipse {
    fn pt_at_t(&self, t: f32) -> (Vector2<f32>, Vector2<f32>) {
        let t = t.clamp(0.0, 1.0);
        let theta = t * 2.0 * std::f32::consts::PI;

        // Position (same math as the C# example).
        let x = self.a * theta.cos();
        let y = self.b * theta.sin();
        let pt = Vector2::new(
            x * self.cos_phi - y * self.sin_phi,
            x * self.sin_phi + y * self.cos_phi,
        );

        // Tangent (d/dθ) before rotation.
        let tx_pre = -self.a * theta.sin();
        let ty_pre = self.b * theta.cos();

        // Rotate tangent.
        let tx = tx_pre * self.cos_phi - ty_pre * self.sin_phi;
        let ty = tx_pre * self.sin_phi + ty_pre * self.cos_phi;

        // Outward normal = perpendicular to tangent.
        let n = {
            let v = Vector2::new(ty, -tx);
            if v == Vector2::zeros() {
                Vector2::x()
            } else {
                v.normalize()
            }
        };

        (pt, n)
    }

    fn length(&self) -> f32 {
        // Ramanujan approximation (same as the C# example).
        let a = self.a;
        let b = self.b;
        std::f32::consts::PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt())
    }
}

pub struct OrientedContour<'a> {
    frame: LocalFrame,
    contour: &'a dyn NormalizedContour2d,
}

impl<'a> OrientedContour<'a> {
    pub fn new(frame: LocalFrame, contour: &'a dyn NormalizedContour2d) -> Self {
        Self { frame, contour }
    }

    pub fn pt_at_t(&self, t: f32) -> (Vector3<f32>, Vector3<f32>) {
        let (pt2, n2) = self.contour.pt_at_t(t);
        let pt3 = vec_to_world(&self.frame, pt2);
        let n3 = vec_dir_to_world(&self.frame, n2);
        (pt3, n3)
    }

    pub fn length(&self) -> f32 {
        self.contour.length()
    }
}

/// Surface modulation queried by (u,v) in [0,1] x [0,1].
pub trait SurfaceModulationUv {
    /// Returns a *normalized* offset (typically in [0,1]).
    fn offset(&self, u: f32, v: f32) -> f32;
}

pub struct SurfaceModulationNoop;

impl SurfaceModulationUv for SurfaceModulationNoop {
    fn offset(&self, _u: f32, _v: f32) -> f32 {
        0.0
    }
}

/// A simple sine wave surface modulation in both U and V directions.
pub struct SurfaceModulationSineWaveUv {
    repeat_u: f32,
    repeat_v: f32,
}

impl SurfaceModulationSineWaveUv {
    pub fn new(repeat_u: i32, repeat_v: i32) -> Self {
        Self {
            repeat_u: repeat_u as f32,
            repeat_v: repeat_v as f32,
        }
    }
}

impl SurfaceModulationUv for SurfaceModulationSineWaveUv {
    fn offset(&self, u: f32, v: f32) -> f32 {
        let u = u.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);

        let u_angle = u * 2.0 * std::f32::consts::PI * self.repeat_u;
        let v_angle = v * 2.0 * std::f32::consts::PI * self.repeat_v;

        // Map to 0..1 (same as the C# example).
        ((u_angle.sin() + 1.0) * 0.25) + ((v_angle.sin() + 1.0) * 0.25)
    }
}

pub struct BaseCylinder<'a> {
    frame: LocalFrame,
    edge_bottom: &'a dyn NormalizedContour2d,
    edge_top: &'a dyn NormalizedContour2d,
    height_mm: f32,
    modulation: &'a dyn SurfaceModulationUv,
    modulation_height_mm: f32,
}

impl<'a> BaseCylinder<'a> {
    pub fn new(
        frame: LocalFrame,
        edge_bottom: &'a dyn NormalizedContour2d,
        edge_top: &'a dyn NormalizedContour2d,
        height_mm: f32,
    ) -> Self {
        Self {
            frame,
            edge_bottom,
            edge_top,
            height_mm,
            modulation: &SurfaceModulationNoop,
            modulation_height_mm: 0.0,
        }
    }

    pub fn set_surface_modulation(
        &mut self,
        modulation: &'a dyn SurfaceModulationUv,
        height_mm: f32,
    ) {
        if height_mm < 0.0 {
            panic!("Modulation height cannot be negative");
        }
        self.modulation = modulation;
        self.modulation_height_mm = height_mm;
    }

    pub fn msh_construct(&self) -> Result<Chapter18BaseCylinderScene> {
        let half_h = self.height_mm * 0.5;
        let frm_top = translate_z(self.frame, half_h);
        let frm_btm = translate_z(self.frame, -half_h);

        let top = OrientedContour::new(frm_top, self.edge_top);
        let btm = OrientedContour::new(frm_btm, self.edge_bottom);

        // Calibrate `t`, so the two contours start at the same position in space.
        let (btm_start, _) = btm.pt_at_t(0.0);
        let mut btm_corr = 0.0f32;
        let mut min_dist = f32::MAX;

        // Adaptively calculate subdivisions from voxel size.
        let voxel = Library::voxel_size_mm().max(1e-6);
        let mut subdiv_u = (btm.length().max(top.length()) / voxel) as usize;
        let mut subdiv_v = (self.height_mm / voxel) as usize;
        subdiv_u += 2;
        subdiv_v += 2;
        subdiv_u = subdiv_u.max(2);
        subdiv_v = subdiv_v.max(2);

        for n in 0..subdiv_u {
            let u = n as f32 / subdiv_u as f32;
            let (pt, _) = top.pt_at_t(u);
            let dist = (btm_start - pt).norm();
            if dist < min_dist {
                min_dist = dist;
                btm_corr = u;
            }
        }

        let mut mesh = Mesh::new()?;
        let top_center = vec_to_world(&frm_top, Vector2::zeros());
        let btm_center = vec_to_world(&frm_btm, Vector2::zeros());
        let top_center_idx = mesh.add_vertex(top_center);
        let btm_center_idx = mesh.add_vertex(btm_center);

        let v_btm = self.generate_edge_vertices(&mut mesh, &btm, &top, 0.0, subdiv_u, btm_corr);
        let v_top = self.generate_edge_vertices(&mut mesh, &btm, &top, 1.0, subdiv_u, btm_corr);

        // Generate top and bottom mesh.
        for u in 0..subdiv_u {
            let next = (u + 1) % subdiv_u;
            mesh.add_triangle_indices(v_btm[next], v_btm[u], btm_center_idx);
            mesh.add_triangle_indices(v_top[u], v_top[next], top_center_idx);
        }

        // Generate mantle.
        let mut prev_edge = v_btm;
        for v in 1..=subdiv_v {
            let cur_edge = if v == subdiv_v {
                v_top.clone()
            } else {
                self.generate_edge_vertices(
                    &mut mesh,
                    &btm,
                    &top,
                    v as f32 / subdiv_v as f32,
                    subdiv_u,
                    btm_corr,
                )
            };

            for u in 0..subdiv_u {
                let next = (u + 1) % subdiv_u;
                mesh.add_quad(
                    prev_edge[u],
                    prev_edge[next],
                    cur_edge[next],
                    cur_edge[u],
                    false,
                );
            }

            prev_edge = cur_edge;
        }

        Ok(Chapter18BaseCylinderScene {
            mesh,
            subdiv_u,
            subdiv_v,
        })
    }

    fn generate_edge_vertices(
        &self,
        mesh: &mut Mesh,
        btm: &OrientedContour<'_>,
        top: &OrientedContour<'_>,
        v: f32,
        subdiv: usize,
        btm_corr: f32,
    ) -> Vec<i32> {
        let mut idx = vec![0i32; subdiv];

        for (u, slot) in idx.iter_mut().enumerate() {
            let u_top = u as f32 / subdiv as f32;
            let mut u_btm = u_top - btm_corr;
            if u_btm < 0.0 {
                u_btm += 1.0;
            }

            let (pt_btm, n_btm) = btm.pt_at_t(u_btm);
            let (pt_top, n_top) = top.pt_at_t(u_top);

            let cur_pt = lerp_vec3(pt_btm, pt_top, v);
            let cur_n = lerp_vec3(n_btm, n_top, v).normalize();

            let u_ratio = u as f32 / subdiv as f32;
            let off = self.modulation.offset(u_ratio, v) * self.modulation_height_mm;

            *slot = mesh.add_vertex(cur_pt + cur_n * off);
        }

        idx
    }
}

pub fn build_chapter_18_base_cylinder_sine_wave_uv() -> Result<Chapter18BaseCylinderScene> {
    let frame = LocalFrame::default();
    let bottom = Circle::new(10.0);
    let top = Ellipse::new_axis_aligned(20.0, 10.0);
    let sine = SurfaceModulationSineWaveUv::new(30, 2);

    let mut cyl = BaseCylinder::new(frame, &bottom, &top, 20.0);
    cyl.set_surface_modulation(&sine, 1.0);
    cyl.msh_construct()
}

fn lerp_vec3(a: Vector3<f32>, b: Vector3<f32>, t: f32) -> Vector3<f32> {
    a + (b - a) * t
}

fn translate_z(frame: LocalFrame, dz: f32) -> LocalFrame {
    frame.translate(frame.local_z() * dz)
}

fn vec_to_world(frame: &LocalFrame, pt: Vector2<f32>) -> Vector3<f32> {
    frame.position() + pt.x * frame.local_x() + pt.y * frame.local_y()
}

fn vec_dir_to_world(frame: &LocalFrame, dir: Vector2<f32>) -> Vector3<f32> {
    dir.x * frame.local_x() + dir.y * frame.local_y()
}
