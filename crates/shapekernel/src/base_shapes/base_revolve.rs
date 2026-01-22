use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::{Frames, LocalFrame};
use crate::modulations::{GenericContour, LineModulation};
use crate::utils::vec_operations;
use crate::utils::MeshBuilder;
use crate::FramesType;
use nalgebra::Vector3;
use std::sync::Arc;

/// Revolved base shape around the Z axis of a reference frame.
///
/// Ported from `BaseRevolve.cs` (core construction + surface query).
pub struct BaseRevolve {
    length_steps: u32,
    polar_steps: u32,
    radial_steps: u32,
    frames: Frames,
    axis_frame: LocalFrame,
    outer_radius_modulation: LineModulation,
    inner_radius_modulation: LineModulation,
    transform: VertexTransform,
}

impl BaseRevolve {
    pub fn new(
        axis_frame: LocalFrame,
        frames: Frames,
        inward_radius: f32,
        outward_radius: f32,
    ) -> Self {
        Self {
            axis_frame,
            frames,
            radial_steps: 100,
            polar_steps: 360,
            length_steps: 500,
            outer_radius_modulation: LineModulation::new_const(outward_radius),
            inner_radius_modulation: LineModulation::new_const(inward_radius),
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_radius(&mut self, inner: LineModulation, outer: LineModulation) {
        self.inner_radius_modulation = inner;
        self.outer_radius_modulation = outer;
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

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    /// Helper to generate `Frames` from a contour distribution (C# `BaseRevolve.aGetFramesFromContour`).
    pub fn frames_from_contour(contour: &GenericContour, frame: Option<LocalFrame>) -> Frames {
        let frame = frame.unwrap_or_default();
        let samples = 500usize;
        let mut points = Vec::with_capacity(samples);

        for i in 0..samples {
            let lr = i as f32 / (samples - 1) as f32;
            let z = lr * contour.total_length;
            let r = contour.modulation.get(lr);
            let rel = Vector3::new(r, 0.0, z);
            points.push(vec_operations::translate_point_onto_frame(&frame, rel));
        }

        Frames::from_points_type(&points, FramesType::Cylindrical, 0.5)
    }

    fn inner_radius_at(&self, length_ratio: f32) -> f32 {
        self.inner_radius_modulation.get(length_ratio)
    }

    fn outer_radius_at(&self, length_ratio: f32) -> f32 {
        self.outer_radius_modulation.get(length_ratio)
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

    /// Surface query (length_ratio, phi_ratio, radius_ratio).
    pub fn surface_point(
        &self,
        length_ratio: f32,
        phi_ratio: f32,
        radius_ratio: f32,
    ) -> Vector3<f32> {
        let spine = self.frames.vec_get_spine_along_length(length_ratio);
        let local_x = self.frames.vec_get_local_x_along_length(length_ratio);

        let phi = 2.0 * std::f32::consts::PI * phi_ratio;

        let outward = self.outer_radius_at(length_ratio);
        let inward = -self.inner_radius_at(length_ratio);
        let r = radius_ratio * (outward - inward) + inward;

        let mut pt = spine + r * local_x;
        pt = vec_operations::rotate_point_around_axis(
            pt,
            phi,
            self.axis_frame.local_z(),
            self.axis_frame.position(),
        );

        (self.transform)(pt)
    }

    fn add_top_surface(&self, mesh: &mut MeshBuilder) {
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

                mesh.add_triangle_vertices(p0, p1, p2);
                mesh.add_triangle_vertices(p0, p2, p3);
            }
        }
    }

    fn add_bottom_surface(&self, mesh: &mut MeshBuilder) {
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

                mesh.add_triangle_vertices(p0, p2, p1);
                mesh.add_triangle_vertices(p0, p3, p2);
            }
        }
    }

    fn add_outer_mantle(&self, mesh: &mut MeshBuilder) {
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

                mesh.add_triangle_vertices(p0, p2, p1);
                mesh.add_triangle_vertices(p0, p3, p2);
            }
        }
    }

    fn add_inner_mantle(&self, mesh: &mut MeshBuilder) {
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

                mesh.add_triangle_vertices(p0, p1, p2);
                mesh.add_triangle_vertices(p0, p2, p3);
            }
        }
    }
}

impl MeshBaseShape for BaseRevolve {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        self.add_top_surface(&mut mesh);
        self.add_inner_mantle(&mut mesh);
        self.add_outer_mantle(&mut mesh);
        self.add_bottom_surface(&mut mesh);
        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BaseRevolve {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BaseRevolve {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
