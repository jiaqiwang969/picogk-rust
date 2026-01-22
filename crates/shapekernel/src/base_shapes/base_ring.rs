use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::LocalFrame;
use crate::modulations::SurfaceModulation;
use crate::utils::MeshBuilder;
use nalgebra::Vector3;
use picogk::Vector3Ext;
use std::sync::Arc;

/// Parametric torus ring (major radius + modulated minor radius).
pub struct BaseRing {
    polar_steps: u32,
    radial_steps: u32,
    ring_radius_mm: f32,
    radius_modulation: SurfaceModulation,
    frame: LocalFrame,
    transform: VertexTransform,
}

impl BaseRing {
    pub fn new(frame: LocalFrame, ring_radius_mm: f32, radius_mm: f32) -> Self {
        Self {
            polar_steps: 360,
            radial_steps: 360,
            ring_radius_mm,
            radius_modulation: SurfaceModulation::new_const(radius_mm),
            frame,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_radius(&mut self, modulation: SurfaceModulation) {
        self.radius_modulation = modulation;
    }

    pub fn set_radial_steps(&mut self, steps: u32) {
        self.radial_steps = steps.max(5);
    }

    pub fn set_polar_steps(&mut self, steps: u32) {
        self.polar_steps = steps.max(5);
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    fn alpha_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.radial_steps as i32 - 1) as f32 * step as f32
    }

    fn phi_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.polar_steps as i32 - 1) as f32 * step as f32
    }

    fn radius_at(&self, phi: f32, alpha: f32) -> f32 {
        self.radius_modulation.get(phi, alpha)
    }

    /// Surface query (alpha_ratio, phi_ratio, radius_ratio).
    pub fn surface_point(
        &self,
        alpha_ratio: f32,
        phi_ratio: f32,
        radius_ratio: f32,
    ) -> Vector3<f32> {
        let alpha = 2.0 * std::f32::consts::PI * alpha_ratio;
        let phi = 2.0 * std::f32::consts::PI * phi_ratio;

        let x = self.ring_radius_mm * alpha.cos();
        let y = self.ring_radius_mm * alpha.sin();

        let spine = self.frame.position() + x * self.frame.local_x() + y * self.frame.local_y();
        let centre = self.frame.position();

        let local_x = (spine - centre).normalized();
        let local_y = self.frame.local_z();
        let _local_z = local_y.cross(&local_x);

        let r = radius_ratio * self.radius_at(phi, alpha);
        let lx = r * phi.cos();
        let ly = r * phi.sin();
        let pt = spine + lx * local_x + ly * local_y;

        (self.transform)(pt)
    }
}

impl MeshBaseShape for BaseRing {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        let radius_ratio = 1.0f32;

        let radial = self.radial_steps as i32;
        let polar = self.polar_steps as i32;

        for i_alpha in 0..radial {
            let mut lower = i_alpha - 1;
            if lower < 0 {
                lower += radial;
            }
            let alpha_ratio1 = self.alpha_ratio_from_step(lower);
            let alpha_ratio2 = self.alpha_ratio_from_step(i_alpha);

            for i_phi in 1..polar {
                let phi_ratio1 = self.phi_ratio_from_step(i_phi - 1);
                let phi_ratio2 = self.phi_ratio_from_step(i_phi);

                let p0 = self.surface_point(alpha_ratio1, phi_ratio1, radius_ratio);
                let p1 = self.surface_point(alpha_ratio2, phi_ratio1, radius_ratio);
                let p2 = self.surface_point(alpha_ratio2, phi_ratio2, radius_ratio);
                let p3 = self.surface_point(alpha_ratio1, phi_ratio2, radius_ratio);

                mesh.add_triangle_vertices(p0, p1, p2);
                mesh.add_triangle_vertices(p0, p2, p3);
            }
        }

        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BaseRing {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BaseRing {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
