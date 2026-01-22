use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::LocalFrame;
use crate::modulations::SurfaceModulation;
use crate::utils::MeshBuilder;
use nalgebra::Vector3;
use std::sync::Arc;

/// Parametric sphere base shape.
pub struct BaseSphere {
    azimuthal_steps: u32,
    polar_steps: u32,
    radius_modulation: SurfaceModulation,
    frame: LocalFrame,
    transform: VertexTransform,
}

impl BaseSphere {
    /// Create a sphere at `frame` with a constant radius (in mm).
    pub fn new(frame: LocalFrame, radius_mm: f32) -> Self {
        Self {
            azimuthal_steps: 360,
            polar_steps: 180,
            radius_modulation: SurfaceModulation::new_const(radius_mm),
            frame,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_radius(&mut self, modulation: SurfaceModulation) {
        self.radius_modulation = modulation;
    }

    pub fn set_azimuthal_steps(&mut self, steps: u32) {
        self.azimuthal_steps = steps.max(3);
    }

    pub fn set_polar_steps(&mut self, steps: u32) {
        self.polar_steps = steps.max(3);
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    fn radius_at(&self, phi: f32, second: f32) -> f32 {
        self.radius_modulation.get(phi, second)
    }

    /// Surface query (phi_ratio, theta_ratio, radius_ratio).
    pub fn surface_point(
        &self,
        phi_ratio: f32,
        theta_ratio: f32,
        radius_ratio: f32,
    ) -> Vector3<f32> {
        let theta = std::f32::consts::PI * theta_ratio;
        let phi = 2.0 * std::f32::consts::PI * phi_ratio;

        let pos = self.frame.position();
        let radius = radius_ratio * self.radius_at(phi, theta);

        let x = radius * phi.cos() * theta.sin();
        let y = radius * phi.sin() * theta.sin();
        let z = radius * theta.cos();

        let pt =
            pos + x * self.frame.local_x() + y * self.frame.local_y() + z * self.frame.local_z();
        (self.transform)(pt)
    }
}

impl MeshBaseShape for BaseSphere {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        let radius_ratio = 1.0f32;

        let az = self.azimuthal_steps as i32;
        let pol = self.polar_steps as i32;

        for i_theta in 1..az {
            let theta_ratio1 = 1.0 / (az - 1) as f32 * (i_theta - 1) as f32;
            let theta_ratio2 = 1.0 / (az - 1) as f32 * i_theta as f32;

            for i_phi in 0..pol {
                let phi_ratio1 = 1.0 / (pol - 1) as f32 * (i_phi - 1) as f32;
                let phi_ratio2 = 1.0 / (pol - 1) as f32 * i_phi as f32;

                let p0 = self.surface_point(phi_ratio1, theta_ratio1, radius_ratio);
                let p1 = self.surface_point(phi_ratio1, theta_ratio2, radius_ratio);
                let p2 = self.surface_point(phi_ratio2, theta_ratio2, radius_ratio);
                let p3 = self.surface_point(phi_ratio2, theta_ratio1, radius_ratio);

                mesh.add_triangle_vertices(p0, p1, p2);
                mesh.add_triangle_vertices(p0, p2, p3);
            }
        }

        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BaseSphere {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BaseSphere {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
