use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::LocalFrame;
use crate::modulations::SurfaceModulation;
use crate::utils::MeshBuilder;
use nalgebra::Vector3;
use std::sync::Arc;

/// Parametric lens shape with inner/outer radius and modulated upper/lower height.
pub struct BaseLens {
    radial_steps: u32,
    polar_steps: u32,
    height_steps: u32,
    inner_radius_mm: f32,
    outer_radius_mm: f32,
    upper_modulation: SurfaceModulation,
    lower_modulation: SurfaceModulation,
    frame: LocalFrame,
    transform: VertexTransform,
}

impl BaseLens {
    pub fn new(
        frame: LocalFrame,
        height_mm: f32,
        inner_radius_mm: f32,
        outer_radius_mm: f32,
    ) -> Self {
        Self {
            radial_steps: 5,
            polar_steps: 360,
            height_steps: 5,
            inner_radius_mm,
            outer_radius_mm,
            lower_modulation: SurfaceModulation::new_const(0.0),
            upper_modulation: SurfaceModulation::new_const(height_mm),
            frame,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_height(&mut self, lower: SurfaceModulation, upper: SurfaceModulation) {
        self.lower_modulation = lower;
        self.upper_modulation = upper;
        self.radial_steps = 500;
    }

    pub fn set_radial_steps(&mut self, steps: u32) {
        self.radial_steps = steps.max(5);
    }

    pub fn set_polar_steps(&mut self, steps: u32) {
        self.polar_steps = steps.max(5);
    }

    pub fn set_height_steps(&mut self, steps: u32) {
        self.height_steps = steps.max(5);
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    fn radius_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.radial_steps as i32 - 1) as f32 * step as f32
    }

    fn phi_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.polar_steps as i32 - 1) as f32 * step as f32
    }

    fn height_ratio_from_step(&self, step: i32) -> f32 {
        1.0 / (self.height_steps as i32 - 1) as f32 * step as f32
    }

    fn height_at(&self, height_ratio: f32, phi: f32, radius_ratio: f32) -> f32 {
        let lower = self.lower_modulation.get(phi, radius_ratio);
        let upper = self.upper_modulation.get(phi, radius_ratio);
        lower + height_ratio * (upper - lower)
    }

    /// Surface query (height_ratio, phi_ratio, radius_ratio).
    pub fn surface_point(
        &self,
        height_ratio: f32,
        phi_ratio: f32,
        radius_ratio: f32,
    ) -> Vector3<f32> {
        let phi = 2.0 * std::f32::consts::PI * phi_ratio;
        let radius =
            (self.outer_radius_mm - self.inner_radius_mm) * radius_ratio + self.inner_radius_mm;

        let z = self.height_at(height_ratio, phi, radius_ratio);
        let x = radius * phi.cos();
        let y = radius * phi.sin();

        let pt = self.frame.position()
            + x * self.frame.local_x()
            + y * self.frame.local_y()
            + z * self.frame.local_z();

        (self.transform)(pt)
    }

    fn add_top_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let height_ratio = 1.0f32;

        for i_phi in 1..self.polar_steps as i32 {
            let phi_ratio1 = self.phi_ratio_from_step(i_phi - 1);
            let phi_ratio2 = self.phi_ratio_from_step(i_phi);

            for i_r in 1..self.radial_steps as i32 {
                let r_ratio1 = self.radius_ratio_from_step(i_r - 1);
                let r_ratio2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(height_ratio, phi_ratio1, r_ratio1);
                let p1 = self.surface_point(height_ratio, phi_ratio1, r_ratio2);
                let p2 = self.surface_point(height_ratio, phi_ratio2, r_ratio2);
                let p3 = self.surface_point(height_ratio, phi_ratio2, r_ratio1);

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
        let height_ratio = 0.0f32;

        for i_phi in 1..self.polar_steps as i32 {
            let phi_ratio1 = self.phi_ratio_from_step(i_phi - 1);
            let phi_ratio2 = self.phi_ratio_from_step(i_phi);

            for i_r in 1..self.radial_steps as i32 {
                let r_ratio1 = self.radius_ratio_from_step(i_r - 1);
                let r_ratio2 = self.radius_ratio_from_step(i_r);

                let p0 = self.surface_point(height_ratio, phi_ratio1, r_ratio1);
                let p1 = self.surface_point(height_ratio, phi_ratio1, r_ratio2);
                let p2 = self.surface_point(height_ratio, phi_ratio2, r_ratio2);
                let p3 = self.surface_point(height_ratio, phi_ratio2, r_ratio1);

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
        let r_ratio = self.radius_ratio_from_step(0);

        for i_phi in 1..self.polar_steps as i32 {
            let phi_ratio1 = self.phi_ratio_from_step(i_phi - 1);
            let phi_ratio2 = self.phi_ratio_from_step(i_phi);

            for i_h in 1..self.height_steps as i32 {
                let h_ratio1 = self.height_ratio_from_step(i_h - 1);
                let h_ratio2 = self.height_ratio_from_step(i_h);

                let p0 = self.surface_point(h_ratio1, phi_ratio1, r_ratio);
                let p1 = self.surface_point(h_ratio2, phi_ratio1, r_ratio);
                let p2 = self.surface_point(h_ratio2, phi_ratio2, r_ratio);
                let p3 = self.surface_point(h_ratio1, phi_ratio2, r_ratio);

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
        let r_ratio = self.radius_ratio_from_step(self.radial_steps as i32 - 1);

        for i_phi in 1..self.polar_steps as i32 {
            let phi_ratio1 = self.phi_ratio_from_step(i_phi - 1);
            let phi_ratio2 = self.phi_ratio_from_step(i_phi);

            for i_h in 1..self.height_steps as i32 {
                let h_ratio1 = self.height_ratio_from_step(i_h - 1);
                let h_ratio2 = self.height_ratio_from_step(i_h);

                let p0 = self.surface_point(h_ratio1, phi_ratio1, r_ratio);
                let p1 = self.surface_point(h_ratio2, phi_ratio1, r_ratio);
                let p2 = self.surface_point(h_ratio2, phi_ratio2, r_ratio);
                let p3 = self.surface_point(h_ratio1, phi_ratio2, r_ratio);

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

impl MeshBaseShape for BaseLens {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        self.add_top_surface(&mut mesh, false);
        self.add_bottom_surface(&mut mesh, true);
        self.add_inner_mantle(&mut mesh, false);
        self.add_outer_mantle(&mut mesh, true);
        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BaseLens {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BaseLens {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
