use picogk::{Lattice, Voxels};
use shapekernel::modulations::SurfaceModulation;
use shapekernel::prelude::*;
use shapekernel::utils::{spline_operations, vec_operations};

pub trait TreadPattern: Send + Sync {
    fn vox_construct(
        &self,
        ref_radius_mm: f32,
        contour_height_mm: f32,
        tread_trafo: VertexTransform,
    ) -> picogk::Result<Voxels>;
}

/// Port of the upstream C# `TreadPattern_01`.
pub struct TreadPattern01;

impl TreadPattern for TreadPattern01 {
    fn vox_construct(
        &self,
        ref_radius_mm: f32,
        contour_height_mm: f32,
        tread_trafo: VertexTransform,
    ) -> picogk::Result<Voxels> {
        let outer = SurfaceModulation::new_func(move |phi, lr| {
            let profile1 = (10.0 * (50.0 * lr).cos()).clamp(0.0, 8.0);
            let profile2 = (10.0 * (50.0 * phi).cos()).clamp(0.0, 8.0);
            ref_radius_mm + profile1 + profile2
        });
        let inner = SurfaceModulation::new_const(ref_radius_mm);

        let mut profile = BasePipe::new(
            LocalFrame::new(),
            contour_height_mm,
            ref_radius_mm,
            ref_radius_mm,
        );
        profile.set_radius(inner, outer);
        profile.set_transformation(tread_trafo);
        profile.vox_construct()
    }
}

/// Port of the upstream C# `TreadPattern_02`.
#[derive(Debug, Clone)]
pub struct TreadPattern02 {
    pub ribs: u32,
    pub radius_steps: u32,
}

impl Default for TreadPattern02 {
    fn default() -> Self {
        Self {
            ribs: 50,
            radius_steps: 100,
        }
    }
}

impl TreadPattern for TreadPattern02 {
    fn vox_construct(
        &self,
        ref_radius_mm: f32,
        contour_height_mm: f32,
        tread_trafo: VertexTransform,
    ) -> picogk::Result<Voxels> {
        let ribs = self.ribs.max(1);
        let radius_steps = self.radius_steps.max(1);

        let mut lattice = Lattice::new()?;
        for i in 0..ribs {
            let phi = 2.0 * std::f32::consts::PI / ribs as f32 * i as f32;

            let n_zigzags = 7usize;
            let d_phi = 0.2f32;
            let mut points = Vec::with_capacity(n_zigzags);
            for j in 0..n_zigzags {
                let z = contour_height_mm / (n_zigzags as f32 - 1.0) * j as f32;
                if j % 2 == 1 {
                    points.push(vec_operations::cyl_point(ref_radius_mm, phi + d_phi, z));
                } else {
                    points.push(vec_operations::cyl_point(ref_radius_mm, phi, z));
                }
            }
            let points = spline_operations::reparameterize_by_spacing(&points, 1.0);

            for s in 0..radius_steps {
                let d_radius_ratio = s as f32 / radius_steps as f32;
                for &pt in &points {
                    let mut max_radius = shapekernel::uf::trans_smooth(2.0, 8.0, pt.z, 15.0, 3.0);
                    max_radius = shapekernel::uf::trans_smooth(
                        max_radius,
                        2.0,
                        pt.z,
                        contour_height_mm - 15.0,
                        3.0,
                    );

                    let d_radius = d_radius_ratio * max_radius;
                    let mut new_pt = vec_operations::update_radius(pt, d_radius);
                    new_pt = tread_trafo(new_pt);
                    lattice.add_sphere(new_pt, 2.0);
                }
            }
        }

        Voxels::from_lattice(&lattice)
    }
}

/// Port of the upstream C# `TreadPattern_03`.
pub struct TreadPattern03;

impl TreadPattern for TreadPattern03 {
    fn vox_construct(
        &self,
        ref_radius_mm: f32,
        contour_height_mm: f32,
        tread_trafo: VertexTransform,
    ) -> picogk::Result<Voxels> {
        let outer = SurfaceModulation::new_func(move |phi, lr| {
            // Ported from `TreadPattern_03.fGetProfileHeight`.
            let profile1 = (10.0 * (50.0 * lr).cos()).clamp(0.0, 8.0);
            let profile2 = (10.0 * (50.0 * phi).cos()).clamp(0.0, 8.0);
            let profile3 = (profile1 + profile2).clamp(0.0, 8.0);
            ref_radius_mm + profile3
        });
        let inner = SurfaceModulation::new_const(ref_radius_mm);

        let mut profile = BasePipe::new(
            LocalFrame::new(),
            contour_height_mm,
            ref_radius_mm,
            ref_radius_mm,
        );
        profile.set_radius(inner, outer);
        profile.set_transformation(tread_trafo);
        profile.vox_construct()
    }
}
