use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::{Frames, LocalFrame};
use crate::modulations::{LineModulation, SurfaceModulation};
use crate::utils::MeshBuilder;
use nalgebra::Vector3;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipeSegmentMethod {
    StartEnd,
    MidRange,
}

/// A partial pipe (cylindrical segment) defined by start/end (or mid/range) angle modulations.
pub struct BasePipeSegment {
    length_steps: u32,
    polar_steps: u32,
    radial_steps: u32,
    outer_radius_modulation: SurfaceModulation,
    inner_radius_modulation: SurfaceModulation,
    frames: Frames,
    method: PipeSegmentMethod,
    range_modulation: LineModulation,
    mid_modulation: LineModulation,
    transform: VertexTransform,
}

impl BasePipeSegment {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        inner_radius_mm: f32,
        outer_radius_mm: f32,
        start_or_mid: LineModulation,
        end_or_range: LineModulation,
        method: PipeSegmentMethod,
    ) -> Self {
        let frames = Frames::new(length_mm, frame, 1.0);
        Self::from_frames_with_steps(
            frames,
            inner_radius_mm,
            outer_radius_mm,
            start_or_mid,
            end_or_range,
            method,
            /* length_steps */ 5,
        )
    }

    pub fn from_frames(
        frames: Frames,
        inner_radius_mm: f32,
        outer_radius_mm: f32,
        start_or_mid: LineModulation,
        end_or_range: LineModulation,
        method: PipeSegmentMethod,
    ) -> Self {
        Self::from_frames_with_steps(
            frames,
            inner_radius_mm,
            outer_radius_mm,
            start_or_mid,
            end_or_range,
            method,
            /* length_steps */ 500,
        )
    }

    fn from_frames_with_steps(
        frames: Frames,
        inner_radius_mm: f32,
        outer_radius_mm: f32,
        start_or_mid: LineModulation,
        end_or_range: LineModulation,
        method: PipeSegmentMethod,
        length_steps: u32,
    ) -> Self {
        let (mid, range) = match method {
            PipeSegmentMethod::StartEnd => {
                let mid = (start_or_mid.clone() + end_or_range.clone()) * 0.5;
                let range = end_or_range - start_or_mid;
                (mid, range)
            }
            PipeSegmentMethod::MidRange => (start_or_mid, end_or_range),
        };

        Self {
            length_steps: length_steps.max(5),
            polar_steps: 360,
            radial_steps: 5,
            inner_radius_modulation: SurfaceModulation::new_const(inner_radius_mm),
            outer_radius_modulation: SurfaceModulation::new_const(outer_radius_mm),
            frames,
            method,
            range_modulation: range,
            mid_modulation: mid,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    pub fn method(&self) -> PipeSegmentMethod {
        self.method
    }

    pub fn set_radius(&mut self, inner: SurfaceModulation, outer: SurfaceModulation) {
        self.inner_radius_modulation = inner;
        self.outer_radius_modulation = outer;
        self.length_steps = 500;
    }

    pub fn set_radial_steps(&mut self, steps: u32) {
        self.radial_steps = steps.max(5);
    }

    pub fn set_polar_steps(&mut self, steps: u32) {
        self.polar_steps = steps.max(5);
    }

    pub fn set_length_steps(&mut self, steps: u32) {
        self.length_steps = steps.max(5);
    }

    fn radius_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.radial_steps as i32 - 1) as f32 * step as f32
    }

    fn phi_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.polar_steps as i32 - 1) as f32 * step as f32
    }

    fn length_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.length_steps as i32 - 1) as f32 * step as f32
    }

    fn inner_radius_at(&self, phi: f32, length_ratio: f32) -> f32 {
        self.inner_radius_modulation.get(phi, length_ratio)
    }

    fn outer_radius_at(&self, phi: f32, length_ratio: f32) -> f32 {
        self.outer_radius_modulation.get(phi, length_ratio)
    }

    fn phi_at(&self, length_ratio: f32, phi_ratio: f32) -> f32 {
        let mid = self.mid_modulation.get(length_ratio);
        let range = self.range_modulation.get(length_ratio);
        mid + (phi_ratio - 0.5) * range
    }

    /// Surface query (length_ratio, phi_ratio, radius_ratio).
    pub fn surface_point(
        &self,
        length_ratio: f32,
        phi_ratio: f32,
        radius_ratio: f32,
    ) -> Vector3<f32> {
        let spine_pos = self.frames.vec_get_spine_along_length(length_ratio);
        let local_x = self.frames.vec_get_local_x_along_length(length_ratio);
        let local_y = self.frames.vec_get_local_y_along_length(length_ratio);

        let phi = self.phi_at(length_ratio, phi_ratio);
        let outer = self.outer_radius_at(phi, length_ratio);
        let inner = self.inner_radius_at(phi, length_ratio);
        let radius = radius_ratio * (outer - inner) + inner;

        let x = radius * phi.cos();
        let y = radius * phi.sin();
        let pt = spine_pos + x * local_x + y * local_y;
        (self.transform)(pt)
    }

    fn add_top_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_len = self.length_steps as i32 - 1;
        let lr = self.length_ratio_from_step(i_len);

        for i_phi in 1..self.polar_steps as i32 {
            let pr1 = self.phi_ratio_from_step(i_phi - 1);
            let pr2 = self.phi_ratio_from_step(i_phi);

            for i_r in 1..self.radial_steps as i32 {
                let rr1 = self.radius_ratio_from_step(i_r - 1);
                let rr2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(lr, pr1, rr1);
                let p1 = self.surface_point(lr, pr1, rr2);
                let p2 = self.surface_point(lr, pr2, rr2);
                let p3 = self.surface_point(lr, pr2, rr1);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_bottom_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let lr = self.length_ratio_from_step(0);

        for i_phi in 1..self.polar_steps as i32 {
            let pr1 = self.phi_ratio_from_step(i_phi - 1);
            let pr2 = self.phi_ratio_from_step(i_phi);

            for i_r in 1..self.radial_steps as i32 {
                let rr1 = self.radius_ratio_from_step(i_r - 1);
                let rr2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(lr, pr1, rr1);
                let p1 = self.surface_point(lr, pr1, rr2);
                let p2 = self.surface_point(lr, pr2, rr2);
                let p3 = self.surface_point(lr, pr2, rr1);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_outer_mantle(&self, mesh: &mut MeshBuilder, flip: bool) {
        let rr = self.radius_ratio_from_step(self.radial_steps as i32 - 1);

        for i_phi in 1..self.polar_steps as i32 {
            let pr1 = self.phi_ratio_from_step(i_phi - 1);
            let pr2 = self.phi_ratio_from_step(i_phi);

            for i_len in 1..self.length_steps as i32 {
                let lr1 = self.length_ratio_from_step(i_len - 1);
                let lr2 = self.length_ratio_from_step(i_len);

                let p0 = self.surface_point(lr1, pr1, rr);
                let p1 = self.surface_point(lr2, pr1, rr);
                let p2 = self.surface_point(lr2, pr2, rr);
                let p3 = self.surface_point(lr1, pr2, rr);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_inner_mantle(&self, mesh: &mut MeshBuilder, flip: bool) {
        let rr = self.radius_ratio_from_step(0);

        for i_phi in 1..self.polar_steps as i32 {
            let pr1 = self.phi_ratio_from_step(i_phi - 1);
            let pr2 = self.phi_ratio_from_step(i_phi);

            for i_len in 1..self.length_steps as i32 {
                let lr1 = self.length_ratio_from_step(i_len - 1);
                let lr2 = self.length_ratio_from_step(i_len);

                let p0 = self.surface_point(lr1, pr1, rr);
                let p1 = self.surface_point(lr2, pr1, rr);
                let p2 = self.surface_point(lr2, pr2, rr);
                let p3 = self.surface_point(lr1, pr2, rr);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_start_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let pr = self.phi_ratio_from_step(0);

        for i_len in 1..self.length_steps as i32 {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_r in 1..self.radial_steps as i32 {
                let rr1 = self.radius_ratio_from_step(i_r - 1);
                let rr2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(lr1, pr, rr1);
                let p1 = self.surface_point(lr1, pr, rr2);
                let p2 = self.surface_point(lr2, pr, rr2);
                let p3 = self.surface_point(lr2, pr, rr1);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_end_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let pr = self.phi_ratio_from_step(self.polar_steps as i32 - 1);

        for i_len in 1..self.length_steps as i32 {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_r in 1..self.radial_steps as i32 {
                let rr1 = self.radius_ratio_from_step(i_r - 1);
                let rr2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(lr1, pr, rr1);
                let p1 = self.surface_point(lr1, pr, rr2);
                let p2 = self.surface_point(lr2, pr, rr2);
                let p3 = self.surface_point(lr2, pr, rr1);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }
}

impl MeshBaseShape for BasePipeSegment {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        self.add_top_surface(&mut mesh, false);
        self.add_bottom_surface(&mut mesh, true);
        self.add_inner_mantle(&mut mesh, false);
        self.add_outer_mantle(&mut mesh, true);
        self.add_start_surface(&mut mesh, false);
        self.add_end_surface(&mut mesh, true);
        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BasePipeSegment {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BasePipeSegment {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
