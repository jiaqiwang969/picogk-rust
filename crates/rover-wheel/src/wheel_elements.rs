use std::sync::Arc;

use nalgebra::Vector3;
use picogk::{Lattice, Result, Voxels};
use shapekernel::prelude::*;
use shapekernel::utils::{spline_operations, vec_operations};

use crate::mesh_util::mesh_apply_transformation;
use crate::rover_wheel::WheelLayer;

pub trait WheelElements {
    fn vox_construct(&self) -> Result<Voxels>;
}

pub struct RectHoles {
    pub layer: WheelLayer,
    pub symmetry: u32,
    pub wall_thickness_mm: f32,
    pub steps: u32,
}

impl RectHoles {
    pub fn new(layer: WheelLayer, symmetry: u32, wall_thickness_mm: f32) -> Self {
        Self::new_with_steps(layer, symmetry, wall_thickness_mm, 100)
    }

    pub fn new_with_steps(
        layer: WheelLayer,
        symmetry: u32,
        wall_thickness_mm: f32,
        steps: u32,
    ) -> Self {
        Self {
            layer,
            symmetry,
            wall_thickness_mm,
            steps: steps.max(5),
        }
    }

    fn supershape_trafo(pt: Vector3<f32>) -> Vector3<f32> {
        // Ported from C# `RectHoles.vecSupershapeTrafo`.
        let z = pt.z;
        let phi = vec_operations::phi(pt);
        let radius = vec_operations::radius(pt);
        let new_radius = radius * shapekernel::uf::super_shape_radius(phi, 4.0, 20.0, 15.0, 15.0);
        vec_operations::cyl_point(new_radius, phi, z)
    }

    pub fn vox_get_holes(&self) -> Result<Voxels> {
        let wheel = Arc::clone(&self.layer.wheel);

        let start_lr = self.layer.start_length_ratio;
        let end_lr = self.layer.end_length_ratio;

        let ref_inner_radius =
            wheel.hub_radius_mm + start_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let ref_outer_radius =
            wheel.hub_radius_mm + end_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);

        let mut list: Vec<Voxels> = Vec::new();

        for i in 0..self.symmetry {
            let phi_mid = (2.0 * std::f32::consts::PI) / self.symmetry as f32 * i as f32;
            let symmetry = self.symmetry as f32;
            let wall = self.wall_thickness_mm;

            let wheel_for_trafo = Arc::clone(&wheel);
            let trafo: VertexTransform = Arc::new(move |pt| {
                // Ported from C# `RectHoles.vecTrafo`.
                let pt = Self::supershape_trafo(pt);

                // Map to (radius_ratio, width_ratio) on a [-1..1] cross-section.
                let radius_ratio = (pt.y + 1.0) / 2.0;
                let width_ratio = pt.x;

                let f_z = pt.z;
                let inner_r = ref_inner_radius + wall;
                let outer_r = ref_outer_radius - wall;
                let new_radius = inner_r + radius_ratio * (outer_r - inner_r);

                let core_gap = 0.5 * wall;
                let max_phi = std::f32::consts::PI / symmetry;
                let max_arc = max_phi * new_radius;
                let arc = max_arc - core_gap;
                let d_phi = arc / new_radius;

                let new_phi = phi_mid + d_phi * width_ratio;
                let new_pt = vec_operations::cyl_point(new_radius, new_phi, f_z);

                wheel_for_trafo.vec_get_wheel_layer_trafo(new_pt)
            });

            let mut hole = BaseCylinder::new(LocalFrame::new(), wheel.ref_width_mm, 1.0);
            hole.set_length_steps(self.steps);
            hole.set_radial_steps(self.steps);
            hole.set_polar_steps(self.steps);
            hole.set_transformation(trafo);
            list.push(hole.vox_construct()?);
        }

        Voxels::combine_all(list.iter())
    }
}

impl WheelElements for RectHoles {
    fn vox_construct(&self) -> Result<Voxels> {
        let holes = self.vox_get_holes()?;
        let mut layer = self.layer.wheel.vox_get_layer_struct(&self.layer)?;
        layer.bool_subtract(&holes);
        Ok(layer)
    }
}

pub struct RosettaStruts {
    pub layer: WheelLayer,
    pub symmetry: u32,
    pub wall_thickness_mm: f32,
    pub curve_samples: usize,
}

impl RosettaStruts {
    pub fn new(layer: WheelLayer, symmetry: u32, wall_thickness_mm: f32) -> Self {
        Self::new_with_curve_samples(layer, symmetry, wall_thickness_mm, 500)
    }

    pub fn new_with_curve_samples(
        layer: WheelLayer,
        symmetry: u32,
        wall_thickness_mm: f32,
        curve_samples: usize,
    ) -> Self {
        Self {
            layer,
            symmetry,
            wall_thickness_mm,
            curve_samples: curve_samples.max(10),
        }
    }
}

impl WheelElements for RosettaStruts {
    fn vox_construct(&self) -> Result<Voxels> {
        let wheel = Arc::clone(&self.layer.wheel);
        let start_lr = self.layer.start_length_ratio;
        let end_lr = self.layer.end_length_ratio;

        let ref_inner_radius =
            wheel.hub_radius_mm + start_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let ref_outer_radius =
            wheel.hub_radius_mm + end_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);

        let d_phi = (2.0 * std::f32::consts::PI) / self.symmetry as f32;
        let d_r = ref_outer_radius - ref_inner_radius;
        let z_list = [
            wheel.ref_width_mm - 0.5 * self.wall_thickness_mm,
            0.5 * self.wall_thickness_mm,
        ];

        let mut vox_list: Vec<Voxels> = Vec::new();
        for &z in &z_list {
            for i in 0..self.symmetry {
                let phi = (2.0 * std::f32::consts::PI) / self.symmetry as f32 * i as f32;

                let pt1 = vec_operations::cyl_point(ref_inner_radius, phi - 0.5 * d_phi, z);
                let radial1 = vec_operations::planar_dir(pt1);
                let pt2 = vec_operations::cyl_point(ref_outer_radius, phi, z);
                let pt3 = vec_operations::cyl_point(ref_inner_radius, phi + 0.5 * d_phi, z);
                let radial3 = vec_operations::planar_dir(pt3);

                let control_points = vec![
                    pt1,
                    pt1 + 0.6 * d_r * radial1,
                    pt2,
                    pt2,
                    pt3 + 0.6 * d_r * radial3,
                    pt3,
                ];
                let points = spline_operations::nurb_spline(control_points, self.curve_samples);

                let lat =
                    shapekernel::sh::lattice_from_line(&points, 0.5 * self.wall_thickness_mm)?;
                vox_list.push(Voxels::from_lattice(&lat)?);
            }
        }

        let mut vox = Voxels::combine_all(vox_list.iter())?;
        vox.project_z_slice(z_list[0], z_list[1]);

        let mesh = vox.as_mesh()?;
        let transformed_mesh =
            mesh_apply_transformation(&mesh, &|pt| wheel.vec_get_wheel_layer_trafo(pt))?;
        Voxels::from_mesh(&transformed_mesh)
    }
}

pub struct TubeStruts {
    pub layer: WheelLayer,
    pub symmetry: u32,
    pub wall_thickness_mm: f32,
    pub circle_samples: usize,
}

impl TubeStruts {
    pub fn new(layer: WheelLayer, symmetry: u32, wall_thickness_mm: f32) -> Self {
        Self {
            layer,
            symmetry,
            wall_thickness_mm,
            circle_samples: 100,
        }
    }
}

impl WheelElements for TubeStruts {
    fn vox_construct(&self) -> Result<Voxels> {
        // Ported from C# `TubeStruts.voxGetStruts` (including symmetry override).
        let wheel = Arc::clone(&self.layer.wheel);
        let start_lr = self.layer.start_length_ratio;
        let end_lr = self.layer.end_length_ratio;

        let ref_inner_radius =
            wheel.hub_radius_mm + start_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let ref_outer_radius =
            wheel.hub_radius_mm + end_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let mid_radius = 0.5 * (ref_inner_radius + ref_outer_radius);
        let range = ref_outer_radius - ref_inner_radius;

        let symmetry_floor = if range.abs() <= f32::EPSILON {
            self.symmetry
        } else {
            (2.0 * std::f32::consts::PI * mid_radius / range).max(0.0) as u32
        };
        let symmetry = self.symmetry.max(symmetry_floor).max(1);

        let circle_samples = self.circle_samples.max(3);
        let z_list = [
            wheel.ref_width_mm - 0.5 * self.wall_thickness_mm,
            0.5 * self.wall_thickness_mm,
        ];

        let mut vox_list: Vec<Voxels> = Vec::new();
        for &z in &z_list {
            for i in 0..symmetry {
                let phi_mid = 2.0 * std::f32::consts::PI / symmetry as f32 * i as f32;
                let mut lattice = Lattice::new()?;

                for n in 0..circle_samples {
                    let phi1 =
                        2.0 * std::f32::consts::PI / circle_samples as f32 * (n as f32 - 1.0);
                    let pt1 = vec_operations::cyl_point(1.0, phi1, z);
                    let pt1 = tube_trafo(
                        pt1,
                        phi_mid,
                        symmetry as f32,
                        ref_inner_radius,
                        ref_outer_radius,
                        self.wall_thickness_mm,
                    );

                    let phi2 = 2.0 * std::f32::consts::PI / circle_samples as f32 * (n as f32);
                    let pt2 = vec_operations::cyl_point(1.0, phi2, z);
                    let pt2 = tube_trafo(
                        pt2,
                        phi_mid,
                        symmetry as f32,
                        ref_inner_radius,
                        ref_outer_radius,
                        self.wall_thickness_mm,
                    );

                    lattice.add_beam(
                        pt1,
                        pt2,
                        0.5 * self.wall_thickness_mm,
                        0.5 * self.wall_thickness_mm,
                    );
                }

                vox_list.push(Voxels::from_lattice(&lattice)?);
            }
        }

        let mut vox = Voxels::combine_all(vox_list.iter())?;
        vox.project_z_slice(z_list[0], z_list[1]);

        let mesh = vox.as_mesh()?;
        let transformed_mesh = crate::mesh_util::mesh_apply_transformation(&mesh, &|pt| {
            wheel.vec_get_wheel_layer_trafo(pt)
        })?;
        Voxels::from_mesh(&transformed_mesh)
    }
}

fn tube_trafo(
    pt: Vector3<f32>,
    phi_mid: f32,
    symmetry: f32,
    ref_inner_radius: f32,
    ref_outer_radius: f32,
    wall_thickness_mm: f32,
) -> Vector3<f32> {
    // Ported from C# `TubeStruts.vecTrafo`.
    let radius_ratio = (pt.y + 1.0) / 2.0;
    let width_ratio = pt.x;

    let new_radius = ref_inner_radius + radius_ratio * (ref_outer_radius - ref_inner_radius);

    let core_gap = 0.5 * wall_thickness_mm;
    let max_phi = std::f32::consts::PI / symmetry;
    let max_arc = max_phi * new_radius;
    let arc = max_arc - core_gap;
    let d_phi = arc / new_radius;
    let new_phi = phi_mid + d_phi * width_ratio;

    vec_operations::cyl_point(new_radius, new_phi, pt.z)
}

pub struct SpiralStruts {
    pub layer: WheelLayer,
    pub symmetry: u32,
    pub wall_thickness_mm: f32,
    pub curve_samples: usize,
}

impl SpiralStruts {
    pub fn new(layer: WheelLayer, symmetry: u32, wall_thickness_mm: f32) -> Self {
        Self {
            layer,
            symmetry,
            wall_thickness_mm,
            curve_samples: 500,
        }
    }
}

impl WheelElements for SpiralStruts {
    fn vox_construct(&self) -> Result<Voxels> {
        // Ported from C# `SpiralStruts.voxConstruct` (including symmetry override).
        let wheel = Arc::clone(&self.layer.wheel);
        let start_lr = self.layer.start_length_ratio;
        let end_lr = self.layer.end_length_ratio;

        let ref_inner_radius =
            wheel.hub_radius_mm + start_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let ref_outer_radius =
            wheel.hub_radius_mm + end_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let mid_radius = 0.5 * (ref_inner_radius + ref_outer_radius);
        let range = ref_outer_radius - ref_inner_radius;

        let symmetry_floor = if range.abs() <= f32::EPSILON {
            self.symmetry
        } else {
            (2.0 * std::f32::consts::PI * mid_radius / range).max(0.0) as u32
        };
        let symmetry = self.symmetry.max(symmetry_floor).max(1);

        let d_phi = 2.0 * (2.0 * std::f32::consts::PI) / symmetry as f32;
        let d_r = ref_outer_radius - ref_inner_radius;
        let z_list = [
            wheel.ref_width_mm - 0.5 * self.wall_thickness_mm,
            0.5 * self.wall_thickness_mm,
        ];

        let mut vox_list: Vec<Voxels> = Vec::new();
        for &z in &z_list {
            for i in 0..symmetry {
                let phi = 2.0 * std::f32::consts::PI / symmetry as f32 * i as f32;

                let pt1 = vec_operations::cyl_point(ref_inner_radius, phi - 0.5 * d_phi, z);
                let radial1 = vec_operations::planar_dir(pt1);
                let pt2 = vec_operations::cyl_point(ref_inner_radius, phi, z);
                let radial2 = vec_operations::planar_dir(pt2);
                let pt3 = vec_operations::cyl_point(ref_inner_radius, phi + 0.5 * d_phi, z);
                let radial3 = vec_operations::planar_dir(pt3);

                let control_points = vec![
                    pt1 + 0.0 * d_r * radial1,
                    pt1 + 0.3 * d_r * radial1,
                    pt2 + 0.4 * d_r * radial2,
                    pt3 + 0.7 * d_r * radial3,
                    pt3 + 1.0 * d_r * radial3,
                ];
                let points =
                    spline_operations::nurb_spline(control_points, self.curve_samples.max(10));

                let lat =
                    shapekernel::sh::lattice_from_line(&points, 0.5 * self.wall_thickness_mm)?;
                vox_list.push(Voxels::from_lattice(&lat)?);
            }
        }

        let mut vox = Voxels::combine_all(vox_list.iter())?;
        vox.project_z_slice(z_list[0], z_list[1]);

        let mesh = vox.as_mesh()?;
        let transformed_mesh = crate::mesh_util::mesh_apply_transformation(&mesh, &|pt| {
            wheel.vec_get_wheel_layer_trafo(pt)
        })?;
        Voxels::from_mesh(&transformed_mesh)
    }
}

pub struct EgyptianStruts {
    pub layer: WheelLayer,
    pub symmetry: u32,
    pub wall_thickness_mm: f32,
    pub curve_samples: usize,
}

impl EgyptianStruts {
    pub fn new(layer: WheelLayer, symmetry: u32, wall_thickness_mm: f32) -> Self {
        Self {
            layer,
            symmetry,
            wall_thickness_mm,
            curve_samples: 500,
        }
    }
}

impl WheelElements for EgyptianStruts {
    fn vox_construct(&self) -> Result<Voxels> {
        // Ported from C# `EgyptianStruts.voxConstruct` (including symmetry override).
        let wheel = Arc::clone(&self.layer.wheel);
        let start_lr = self.layer.start_length_ratio;
        let end_lr = self.layer.end_length_ratio;

        let ref_inner_radius =
            wheel.hub_radius_mm + start_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let ref_outer_radius =
            wheel.hub_radius_mm + end_lr * (wheel.outer_radius_mm - wheel.hub_radius_mm);
        let mid_radius = 0.5 * (ref_inner_radius + ref_outer_radius);
        let range = ref_outer_radius - ref_inner_radius;

        let symmetry_floor = if range.abs() <= f32::EPSILON {
            self.symmetry
        } else {
            (2.0 * std::f32::consts::PI * mid_radius / range).max(0.0) as u32
        };
        let symmetry = self.symmetry.max(symmetry_floor).max(1);

        let d_phi = 2.0 * std::f32::consts::PI / symmetry as f32;
        let d_r = ref_outer_radius - ref_inner_radius;
        let z_list = [
            wheel.ref_width_mm - 0.5 * self.wall_thickness_mm,
            0.5 * self.wall_thickness_mm,
        ];

        let mut vox_list: Vec<Voxels> = Vec::new();
        for &z in &z_list {
            for i in 0..symmetry {
                let phi = 2.0 * std::f32::consts::PI / symmetry as f32 * i as f32;

                let pt1 = vec_operations::cyl_point(ref_inner_radius, phi - 0.5 * d_phi, z);
                let radial1 = vec_operations::planar_dir(pt1);
                let pt3 = vec_operations::cyl_point(ref_inner_radius, phi + 0.4 * d_phi, z);
                let radial3 = vec_operations::planar_dir(pt3);

                let control_points = vec![
                    pt1 + 0.0 * d_r * radial1,
                    pt1 + 0.3 * d_r * radial1,
                    pt3 + 0.1 * d_r * radial3,
                    pt3 + 0.9 * d_r * radial3,
                    pt1 + 0.7 * d_r * radial1,
                    pt1 + 1.0 * d_r * radial1,
                ];
                let points =
                    spline_operations::nurb_spline(control_points, self.curve_samples.max(10));

                let lat =
                    shapekernel::sh::lattice_from_line(&points, 0.5 * self.wall_thickness_mm)?;
                vox_list.push(Voxels::from_lattice(&lat)?);
            }
        }

        let mut vox = Voxels::combine_all(vox_list.iter())?;
        vox.project_z_slice(z_list[0], z_list[1]);

        let mesh = vox.as_mesh()?;
        let transformed_mesh = crate::mesh_util::mesh_apply_transformation(&mesh, &|pt| {
            wheel.vec_get_wheel_layer_trafo(pt)
        })?;
        Voxels::from_mesh(&transformed_mesh)
    }
}
