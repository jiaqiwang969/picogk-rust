use std::path::Path;

use nalgebra::Vector3;
use picogk::Vector3Ext;
use picogk::{Lattice, Voxels};
use shapekernel::prelude::*;
use shapekernel::utils::vec_operations;

use crate::construction_modules::{ScrewHole, ThreadCutter, ThreadReinforcement};
use crate::export::{export_path, ExportKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fluid {
    Cool,
    Hot,
}

/// Port of the upstream C# `HelixHeatX` demo application.
pub struct HelixHeatX {
    first_inlet_frame: LocalFrame,
    second_inlet_frame: LocalFrame,
    first_outlet_frame: LocalFrame,
    second_outlet_frame: LocalFrame,
    centre_bottom_frame: LocalFrame,
    io_radius_mm: f32,
    bounding: Voxels,
    plate_thickness_mm: f32,
    wall_thickness_mm: f32,

    // Controls runtime; keep defaults matching the C# reference, but allow faster configs.
    sample_step_mm: f32,
    spline_samples: usize,
}

impl HelixHeatX {
    pub fn new_default() -> picogk::Result<Self> {
        let half_io_length_spacing = 75.0f32;
        let half_io_width_spacing = 26.5f32;

        let first_inlet_frame = LocalFrame::with_z(
            Vector3::new(-half_io_length_spacing, -half_io_width_spacing, 50.0),
            -Vector3::x(),
        );
        let second_inlet_frame = LocalFrame::with_z(
            Vector3::new(-half_io_length_spacing, half_io_width_spacing, 50.0),
            -Vector3::x(),
        );
        let first_outlet_frame = LocalFrame::with_z(
            Vector3::new(half_io_length_spacing, -half_io_width_spacing, 50.0),
            Vector3::x(),
        );
        let second_outlet_frame = LocalFrame::with_z(
            Vector3::new(half_io_length_spacing, half_io_width_spacing, 50.0),
            Vector3::x(),
        );

        let centre_bottom_frame =
            LocalFrame::with_zx(Vector3::new(-50.0, 0.0, 50.0), Vector3::z(), Vector3::x());

        let outer_box = BaseBox::new(
            LocalFrame::with_position(Vector3::new(0.0, 0.0, -4.0)),
            107.0,
            2.0 * half_io_length_spacing + 24.0,
            104.0,
        );
        let bounding = outer_box.vox_construct()?;

        Ok(Self {
            first_inlet_frame,
            second_inlet_frame,
            first_outlet_frame,
            second_outlet_frame,
            centre_bottom_frame,
            io_radius_mm: 7.0,
            bounding,
            plate_thickness_mm: 3.5,
            wall_thickness_mm: 0.8,
            sample_step_mm: 0.005,
            spline_samples: 500,
        })
    }

    /// Return a clone of the configured bounding voxels.
    pub fn bounding(&self) -> picogk::Result<Voxels> {
        self.bounding.duplicate()
    }

    pub fn set_sample_step_mm(&mut self, step_mm: f32) {
        self.sample_step_mm = step_mm.max(1e-6);
    }

    pub fn set_spline_samples(&mut self, samples: usize) {
        self.spline_samples = samples.max(2);
    }

    fn vec_trafo(&self, pt_local: Vector3<f32>) -> Vector3<f32> {
        vec_operations::translate_point_onto_frame(&self.centre_bottom_frame, pt_local)
    }

    fn inner_radius(&self, phi: f32, _length_ratio: f32) -> f32 {
        10.0 * shapekernel::uf::super_shape_radius_preset(phi, shapekernel::uf::SuperShape::Round)
    }

    fn outer_radius(&self, phi: f32, _length_ratio: f32) -> f32 {
        50.0 * shapekernel::uf::super_shape_radius_preset(phi, shapekernel::uf::SuperShape::Quad)
    }

    fn add_centre_piece(&self, vox_outer_volume: &mut Voxels) -> picogk::Result<()> {
        let box1 = BaseBox::new(self.centre_bottom_frame, 100.0, 20.0, 2.0).vox_construct()?;
        vox_outer_volume.bool_add(&box1);
        Ok(())
    }

    fn get_inlet(
        &self,
        fluid: Fluid,
        pt1: Vector3<f32>,
        pt2: Vector3<f32>,
        beam: f32,
    ) -> picogk::Result<(Voxels, Voxels)> {
        // Ported from `IOPipes.cs:GetInlet`.
        let mut end = self.second_inlet_frame.position();
        let end_dir = -Vector3::x();

        let length_dir = (pt2 - pt1).normalized();
        let mut normal = Vector3::y().cross(&length_dir);
        let mut start_dir = length_dir.cross(&normal);

        if fluid == Fluid::Hot {
            end = self.first_inlet_frame.position();
            normal = (-Vector3::z()).cross(&length_dir);
            start_dir = length_dir.cross(&normal);
        }

        let inlet_radius = self.io_radius_mm;
        let start = 0.5 * (pt1 + pt2);
        let start_ori = (pt2 - pt1).normalized();
        let start_length = (pt2 - start).norm();

        let spline = TangentialControlSpline::new_with_options(
            start,
            end,
            start_dir,
            end_dir,
            Some(20.0),
            Some(10.0),
            false,
            false,
        );
        let points = spline.points(self.spline_samples);

        let mut lat_inlet = Lattice::new()?;
        let mut lat_splitter = Lattice::new()?;

        for (i, &pt) in points.iter().enumerate() {
            let length_ratio = i as f32 / points.len().max(1) as f32;
            let local_x = start_ori;

            let beam2 = shapekernel::uf::trans_fixed(beam, inlet_radius, length_ratio);
            let length2 = shapekernel::uf::trans_fixed(start_length, 0.0, length_ratio);
            let tip_extension = shapekernel::uf::trans_fixed(3.0, 10.0, length_ratio);

            let a = pt - length2 * local_x;
            let b = pt + length2 * local_x;

            let top_splitter_beam = shapekernel::uf::trans_fixed(0.4, 1.0, length_ratio);
            if a.z > b.z {
                let p3 = a + tip_extension * Vector3::z();
                lat_inlet.add_beam_with_cap(a, p3, beam2, 0.2, false);

                let s0 = b - Vector3::z() * 10.0;
                let s1 = p3 + beam2 * Vector3::z();
                let s2 = p3 + (beam2 + 5.0) * Vector3::z();
                let s3 = p3 + (beam2 + 10.0) * Vector3::z();

                lat_splitter.add_beam(s0, s1, 0.4, 0.4);
                lat_splitter.add_beam(s1, s2, 0.4, top_splitter_beam);
                lat_splitter.add_beam(s2, s3, top_splitter_beam, top_splitter_beam);
            } else {
                let p3 = b + tip_extension * Vector3::z();
                lat_inlet.add_beam_with_cap(b, p3, beam2, 0.2, false);

                let s0 = a - Vector3::z() * 10.0;
                let s1 = p3 + beam2 * Vector3::z();
                let s2 = p3 + (beam2 + 5.0) * Vector3::z();
                let s3 = p3 + (beam2 + 10.0) * Vector3::z();

                lat_splitter.add_beam(s0, s1, 0.4, 0.4);
                lat_splitter.add_beam(s1, s2, 0.4, top_splitter_beam);
                lat_splitter.add_beam(s2, s3, top_splitter_beam, top_splitter_beam);
            }

            lat_inlet.add_beam(a, b, beam2, beam2);
        }

        let vox_inlet = Voxels::from_lattice(&lat_inlet)?;
        let mut vox_splitter = Voxels::from_lattice(&lat_splitter)?;
        vox_splitter.bool_intersect(&vox_inlet);
        Ok((vox_inlet, vox_splitter))
    }

    fn get_outlet(
        &self,
        fluid: Fluid,
        pt1: Vector3<f32>,
        pt2: Vector3<f32>,
        beam: f32,
    ) -> picogk::Result<(Voxels, Voxels)> {
        // Ported from `IOPipes.cs:GetOutlet`.
        let mut end = self.second_outlet_frame.position();
        let end_dir = Vector3::x();

        let length_dir = (pt2 - pt1).normalized();
        let mut normal = Vector3::y().cross(&length_dir);
        let mut start_dir = length_dir.cross(&normal);

        if fluid == Fluid::Hot {
            end = self.first_outlet_frame.position();
            normal = Vector3::z().cross(&length_dir);
            start_dir = length_dir.cross(&normal);
        }

        let outlet_radius = self.io_radius_mm;
        let start = 0.5 * (pt1 + pt2);
        let start_ori = (pt2 - pt1).normalized();
        let start_length = (pt2 - start).norm();

        let spline = TangentialControlSpline::new_with_options(
            start,
            end,
            start_dir,
            end_dir,
            Some(20.0),
            Some(10.0),
            false,
            false,
        );
        let points = spline.points(self.spline_samples);

        let mut lat_outlet = Lattice::new()?;
        let mut lat_splitter = Lattice::new()?;

        for (i, &pt) in points.iter().enumerate() {
            let length_ratio = i as f32 / points.len().max(1) as f32;
            let local_x = start_ori;

            let beam2 = shapekernel::uf::trans_fixed(beam, outlet_radius, length_ratio);
            let length2 = shapekernel::uf::trans_fixed(start_length, 0.0, length_ratio);
            let tip_extension = shapekernel::uf::trans_fixed(3.0, 10.0, length_ratio);

            let a = pt - length2 * local_x;
            let b = pt + length2 * local_x;

            let top_splitter_beam = shapekernel::uf::trans_fixed(0.4, 1.0, length_ratio);
            if a.z > b.z {
                let p3 = a + tip_extension * Vector3::z();
                lat_outlet.add_beam_with_cap(a, p3, beam2, 0.2, false);

                let s0 = b - Vector3::z() * 10.0;
                let s1 = p3 + beam2 * Vector3::z();
                let s2 = p3 + (beam2 + 5.0) * Vector3::z();
                let s3 = p3 + (beam2 + 10.0) * Vector3::z();

                lat_splitter.add_beam(s0, s1, 0.4, 0.4);
                lat_splitter.add_beam(s1, s2, 0.4, top_splitter_beam);
                lat_splitter.add_beam(s2, s3, top_splitter_beam, top_splitter_beam);
            } else {
                let p3 = b + tip_extension * Vector3::z();
                lat_outlet.add_beam_with_cap(b, p3, beam2, 0.2, false);

                let s0 = a - Vector3::z() * 10.0;
                let s1 = p3 + beam2 * Vector3::z();
                let s2 = p3 + (beam2 + 5.0) * Vector3::z();
                let s3 = p3 + (beam2 + 10.0) * Vector3::z();

                lat_splitter.add_beam(s0, s1, 0.4, 0.4);
                lat_splitter.add_beam(s1, s2, 0.4, top_splitter_beam);
                lat_splitter.add_beam(s2, s3, top_splitter_beam, top_splitter_beam);
            }

            lat_outlet.add_beam(a, b, beam2, beam2);
        }

        let vox_outlet = Voxels::from_lattice(&lat_outlet)?;
        let mut vox_splitter = Voxels::from_lattice(&lat_splitter)?;
        vox_splitter.bool_intersect(&vox_outlet);
        Ok((vox_outlet, vox_splitter))
    }

    fn get_helical_void(&self, fluid: Fluid) -> picogk::Result<(Voxels, Voxels)> {
        // Ported from `HelicalVoids.cs:GetHelicalVoid`.
        let mut phi_start = std::f32::consts::PI;
        if fluid == Fluid::Cool {
            phi_start = 0.0;
        }

        let beam = 0.5 * self.plate_thickness_mm;
        let start_z = 0.0f32;
        let end_z = 100.0f32;
        let total_len = end_z - start_z;
        let inter_plate_thickness = self.wall_thickness_mm;

        let n_turns =
            (total_len / (2.0 * self.plate_thickness_mm + 2.0 * inter_plate_thickness)) as u32;
        let turns = n_turns as f32 - 0.5;
        let slope = (turns * 2.0 * std::f32::consts::PI) / total_len;

        let mut lat_void = Lattice::new()?;
        let mut first_pt1 = Vector3::zeros();
        let mut first_pt2 = Vector3::zeros();
        let mut last_pt1 = Vector3::zeros();
        let mut last_pt2 = Vector3::zeros();

        let n_samples = (total_len / self.sample_step_mm) as usize;
        for i in 0..n_samples {
            let lr = i as f32 / n_samples.max(1) as f32;
            let z = start_z + lr * (end_z - start_z);
            let phi = phi_start + slope * (z - start_z);
            let inner_r = self.inner_radius(phi, lr);
            let outer_r = self.outer_radius(phi, lr) - beam;

            let mut pt1 = vec_operations::cyl_point(inner_r, phi, z);
            let mut pt2 = vec_operations::cyl_point(outer_r, phi, z);
            pt1 = self.vec_trafo(pt1);
            pt2 = self.vec_trafo(pt2);

            let pt3 = pt1 + Vector3::z() * 3.0;
            let pt4 = pt2 + Vector3::z() * 3.0;

            lat_void.add_beam(pt1, pt2, beam, beam);
            lat_void.add_beam(pt1, pt3, beam, 0.2);
            lat_void.add_beam(pt2, pt4, beam, 0.2);

            if i == 0 {
                first_pt1 = pt1;
                first_pt2 = pt2;
            }
            if i + 1 == n_samples {
                last_pt1 = pt1;
                last_pt2 = pt2;
            }
        }

        let vox_helical_void = Voxels::from_lattice(&lat_void)?;
        let (vox_inlet, vox_inlet_splitter) = self.get_inlet(fluid, first_pt1, first_pt2, beam)?;
        let (vox_outlet, vox_outlet_splitter) = self.get_outlet(fluid, last_pt1, last_pt2, beam)?;

        let mut vox_inner = vox_inlet;
        vox_inner.bool_add(&vox_outlet);
        vox_inner.bool_add(&vox_helical_void);

        let mut vox_splitters = vox_inlet_splitter;
        vox_splitters.bool_add(&vox_outlet_splitter);
        Ok((vox_inner, vox_splitters))
    }

    fn vox_get_turning_fins(&self, fluid: Fluid) -> picogk::Result<Voxels> {
        // Ported from `InternalFins.cs:voxGetTurningFins`.
        let mut phi_start = std::f32::consts::PI;
        if fluid == Fluid::Cool {
            phi_start = 0.0;
        }

        let wall_thickness = 0.4f32;
        let beam = 0.5 * wall_thickness;
        let start_z = 0.0f32;
        let end_z = 100.0f32;
        let total_len = end_z - start_z;
        let inter_plate_thickness = 0.8f32;

        let n_turns =
            (total_len / (2.0 * self.plate_thickness_mm + 2.0 * inter_plate_thickness)) as u32;
        let turns = n_turns as f32 - 0.5;
        let slope = (turns * 2.0 * std::f32::consts::PI) / total_len;

        let mut lat = Lattice::new()?;
        let n_samples = (total_len / self.sample_step_mm) as usize;
        for i in 0..n_samples {
            let lr = i as f32 / n_samples.max(1) as f32;
            let z = start_z + lr * (end_z - start_z);
            let phi = phi_start + slope * (z - start_z);
            let mut phi_deg = phi / std::f32::consts::PI * 180.0;
            phi_deg = phi_deg.rem_euclid(360.0);

            let d_angle = 20.0;
            if (phi_deg > 45.0 - d_angle && phi_deg < 45.0 + d_angle)
                || (phi_deg > 135.0 - d_angle && phi_deg < 135.0 + d_angle)
                || (phi_deg > 225.0 - d_angle && phi_deg < 225.0 + d_angle)
                || (phi_deg > 315.0 - d_angle && phi_deg < 315.0 + d_angle)
            {
                let n_fins = 20usize;
                for j in 0..n_fins {
                    let jf = j as f32;
                    let nf = n_fins as f32;
                    let phi_fin =
                        phi - 15.0 / 180.0 * std::f32::consts::PI * (3.0 * (jf / nf - 0.5)).cos();

                    let inner_r = self.inner_radius(phi_fin, lr);
                    let outer_r = self.outer_radius(phi_fin, lr) - beam;
                    let radius = inner_r + 5.0 + jf / (nf - 1.0) * (outer_r - 10.0 - inner_r);

                    let mut p1 = vec_operations::cyl_point(
                        radius,
                        phi_fin,
                        z - 0.5 * self.plate_thickness_mm,
                    );
                    let mut p2 = vec_operations::cyl_point(
                        radius,
                        phi_fin,
                        z + 0.5 * self.plate_thickness_mm,
                    );
                    p1 = self.vec_trafo(p1);
                    p2 = self.vec_trafo(p2);
                    p1.z -= 1.5;
                    p2.z -= 1.5;

                    let p3 = 0.5 * (p1 + p2);
                    let p4 = p3 + Vector3::z() * 3.0;
                    lat.add_beam(p1, p4, beam, beam);
                    lat.add_beam(p2, p4, beam, beam);
                }
            }
        }

        Voxels::from_lattice(&lat)
    }

    fn vox_get_straight_fins(&self, fluid: Fluid) -> picogk::Result<Voxels> {
        // Ported from `InternalFins.cs:voxGetStraightFins`.
        let mut phi_start = std::f32::consts::PI;
        if fluid == Fluid::Cool {
            phi_start = 0.0;
        }

        let wall_thickness = 0.4f32;
        let beam = 0.5 * wall_thickness;
        let start_z = 0.0f32;
        let end_z = 100.0f32;
        let total_len = end_z - start_z;
        let inter_plate_thickness = 0.8f32;

        let n_turns =
            (total_len / (2.0 * self.plate_thickness_mm + 2.0 * inter_plate_thickness)) as u32;
        let turns = n_turns as f32 - 0.5;
        let slope = (turns * 2.0 * std::f32::consts::PI) / total_len;

        let mut lat = Lattice::new()?;
        let n_samples = (total_len / self.sample_step_mm) as usize;
        for i in 0..n_samples {
            let lr = i as f32 / n_samples.max(1) as f32;
            let z = start_z + lr * (end_z - start_z);
            let phi = phi_start + slope * (z - start_z);
            let mut phi_deg = phi / std::f32::consts::PI * 180.0;
            phi_deg = phi_deg.rem_euclid(360.0);

            let d_angle = 15.0;
            let is_straight = (phi_deg > 0.0 - d_angle && phi_deg < 0.0 + d_angle)
                || (phi_deg > 360.0 - d_angle && phi_deg < 360.0 + d_angle)
                || (phi_deg > 180.0 - d_angle && phi_deg < 180.0 + d_angle);

            let is_twist_90 = phi_deg > 90.0 - d_angle && phi_deg < 90.0 + d_angle;
            let is_twist_270 = phi_deg > 270.0 - d_angle && phi_deg < 270.0 + d_angle;

            if is_straight || is_twist_90 || is_twist_270 {
                let n_fins = 8usize;
                for j in 0..n_fins {
                    let jf = j as f32;
                    let nf = n_fins as f32;
                    let phi_fin =
                        phi - 15.0 / 180.0 * std::f32::consts::PI * (3.0 * (jf / nf - 0.5)).cos();

                    let inner_r = self.inner_radius(phi_fin, lr);
                    let outer_r = self.outer_radius(phi_fin, lr) - beam;
                    let radius = inner_r + 5.0 + jf / (nf - 1.0) * (outer_r - 10.0 - inner_r);

                    let mut p1 = vec_operations::cyl_point(
                        radius,
                        phi_fin,
                        z - 0.5 * self.plate_thickness_mm,
                    );
                    let mut p2 = vec_operations::cyl_point(
                        radius,
                        phi_fin,
                        z + 0.5 * self.plate_thickness_mm,
                    );
                    p1 = self.vec_trafo(p1);
                    p2 = self.vec_trafo(p2);
                    p1.z -= 1.5;
                    p2.z -= 1.5;

                    let p3 = 0.5 * (p1 + p2);

                    if is_twist_90 || is_twist_270 {
                        // Upstream uses the same expression for both branches.
                        let turn_phi = (phi_deg - 270.0 + d_angle) / (2.0 * d_angle)
                            * 2.0
                            * std::f32::consts::PI;
                        p1 = vec_operations::rotate_around_z_with_origin(p1, turn_phi, p3);
                        p2 = vec_operations::rotate_around_z_with_origin(p2, turn_phi, p3);
                    }

                    let p4 = p3 + Vector3::z() * 3.0;
                    lat.add_beam(p1, p4, beam, beam);
                    lat.add_beam(p2, p4, beam, beam);
                }
            }
        }

        Voxels::from_lattice(&lat)
    }

    fn vox_get_outer_structure(&self) -> picogk::Result<Voxels> {
        // Ported from `OuterStructure.cs:voxGetOuterStructure`.
        let total_len = 100.0f32;
        let beam = 1.0f32;
        let side_phis = [
            0.0,
            0.5 * std::f32::consts::PI,
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ];

        let mut lattice = Lattice::new()?;
        let mut z = 0.0f32;
        while z < total_len {
            let lr = z / total_len;
            for &side_phi in &side_phis {
                let phi0 = 0.25
                    * std::f32::consts::PI
                    * (2.0 * 2.0 * std::f32::consts::PI / total_len * z).cos();

                for sign in [-1.0f32, 1.0f32] {
                    let phi = side_phi + sign * phi0;
                    let inner_r = self.outer_radius(phi, lr) - 15.0;
                    let outer_r = self.outer_radius(phi, lr) + 15.0;
                    let mut p1 = vec_operations::cyl_point(inner_r, phi, z);
                    let mut p2 = vec_operations::cyl_point(outer_r, phi, z);
                    p1 = self.vec_trafo(p1);
                    p2 = self.vec_trafo(p2);
                    lattice.add_beam(p1, p2, beam, beam);
                }
            }
            z += 0.3;
        }

        let mut vox = Voxels::from_lattice(&lattice)?;
        vox.over_offset(5.0, 0.5);
        vox.smoothen(1.0);
        vox.bool_intersect(&self.bounding);
        Ok(vox)
    }

    fn get_flange(&self) -> picogk::Result<(Voxels, Voxels, Voxels)> {
        // Ported from `Flange.cs:GetFlange`.
        let core_radius = 5.0;
        let max_radius = 6.0;
        let cut_length = 24.0;
        let screw_thread_radius = 3.5;
        let screw_thread_length = 2.0;
        let screw_head_radius = 7.0;
        let screw_head_length = 10.0;

        let x_values = [-60.0, 60.0];
        let y_values = [-38.0, 0.0, 38.0];

        let mut flange_list: Vec<Voxels> = Vec::new();
        let mut cutter_list: Vec<Voxels> = Vec::new();
        let mut screw_list: Vec<Voxels> = Vec::new();

        for &x in &x_values {
            for &y in &y_values {
                let pt = Vector3::new(x, y, 0.0);

                let screw = ScrewHole::new(
                    LocalFrame::with_position(pt + Vector3::z() * 6.0),
                    screw_thread_length,
                    screw_thread_radius,
                    screw_head_length,
                    screw_head_radius,
                );
                screw_list.push(screw.vox_construct()?);

                let cyl =
                    BaseCylinder::new(LocalFrame::with_position(pt), 8.0, screw_head_radius + 5.0);
                flange_list.push(cyl.vox_construct()?);

                let cutter = ThreadCutter::new(
                    LocalFrame::with_position(pt - Vector3::z() * 10.0),
                    cut_length,
                    max_radius,
                    core_radius,
                    1.3,
                );
                cutter_list.push(cutter.vox_construct()?);
            }
        }

        let screws = Voxels::combine_all(screw_list.iter())?;
        let cutters = Voxels::combine_all(cutter_list.iter())?;
        let flange = Voxels::combine_all(flange_list.iter())?;
        Ok((flange, screws, cutters))
    }

    fn vox_get_io_supports(&self) -> picogk::Result<Voxels> {
        // Ported from `IOSupports.cs:voxGetIOSupports`.
        let min_beam = 1.0f32;
        let mut lattice = Lattice::new()?;
        let frames = [
            self.first_inlet_frame,
            self.first_outlet_frame,
            self.second_inlet_frame,
            self.second_outlet_frame,
        ];

        for frame in frames {
            let mut backward_angle1 = -50.0 / 180.0 * std::f32::consts::PI;
            if frame.position().x > 0.0 {
                backward_angle1 = -backward_angle1;
            }

            let mut backward_angle2 = -20.0 / 180.0 * std::f32::consts::PI;
            if frame.position().x > 0.0 {
                backward_angle2 = -backward_angle2;
            }

            let mut inward_angle = 15.0 / 180.0 * std::f32::consts::PI;
            if frame.position().y > 0.0 {
                inward_angle = -inward_angle;
            }

            let mut dir1 =
                vec_operations::rotate_around_axis(-Vector3::z(), backward_angle1, Vector3::y());
            dir1 = vec_operations::rotate_around_axis(dir1, inward_angle, Vector3::x());

            let mut dir2 =
                vec_operations::rotate_around_axis(-Vector3::z(), backward_angle2, Vector3::y());
            dir2 = vec_operations::rotate_around_axis(dir2, inward_angle, Vector3::x());

            for ds in 0..30 {
                let ds = ds as f32;
                let lr = ds / 30.0;
                let max_beam = shapekernel::uf::trans_fixed(
                    self.io_radius_mm + 6.0,
                    self.io_radius_mm + 2.0,
                    lr,
                );
                let dh = (max_beam - min_beam) / (30.0 / 180.0 * std::f32::consts::PI).tan();

                let pt1 = frame.position() + (10.0 - ds) * frame.local_z();
                let kink = pt1 + dh * dir2;
                let pt2 = kink - (kink.z / dir1.z) * dir1;

                lattice.add_beam(pt1, kink, max_beam, min_beam);
                lattice.add_beam(kink, pt2, min_beam, min_beam);
            }
        }

        Voxels::from_lattice(&lattice)
    }

    fn vox_get_io_threads(&self) -> picogk::Result<Voxels> {
        // Ported from `IOThreads.cs:voxGetIOThreads`.
        let mut list: Vec<Voxels> = Vec::new();
        let outer_radius = 14.0f32;
        let length = 12.0f32;
        let shift = Vector3::z();

        let mut frames = [
            self.first_inlet_frame,
            self.second_inlet_frame,
            self.first_outlet_frame,
            self.second_outlet_frame,
        ];

        for frame in &mut frames {
            *frame = frame.translate(shift);
            *frame = frame.invert(true, false);
            *frame = frame.translate(-length * frame.local_z());
        }

        for frame in frames {
            let thr = ThreadReinforcement::new(frame, length, self.io_radius_mm, outer_radius);
            list.push(thr.vox_construct()?);
        }

        Voxels::combine_all(list.iter())
    }

    fn vox_get_io_cuts(&self) -> picogk::Result<Voxels> {
        // Ported from `IOCuts.cs:voxGetIOCuts`.
        let mut list: Vec<Voxels> = Vec::new();
        let cut_radius = 2.5f32;
        let cut_length = 12.0f32;

        let cuts = [
            self.first_inlet_frame,
            self.second_inlet_frame,
            self.first_outlet_frame,
            self.second_outlet_frame,
        ];

        for frame in cuts {
            let manifold = LatticeManifold::new(frame, cut_length, cut_radius, 60.0, true, 0.1);
            list.push(manifold.vox_construct()?);
        }

        for frame in cuts {
            let frame = frame.translate((cut_length + 2.0) * frame.local_z());
            let lat = shapekernel::sh::lattice_from_beam_tapered(
                frame.position(),
                frame.position() - 4.0 * frame.local_z(),
                7.0,
                2.0,
                false,
            )?;
            list.push(Voxels::from_lattice(&lat)?);
        }

        Voxels::combine_all(list.iter())
    }

    fn vox_get_print_web(&self) -> picogk::Result<Voxels> {
        // Ported from `PrintWeb.cs:voxGetPrintWeb`.
        let z = -4.0f32;
        let beam = 0.8f32;
        let dx = 10.0f32;
        let y = 70.0f32;

        let mut lattice = Lattice::new()?;
        let mut x = 0.0f32;
        while x <= 60.0 + f32::EPSILON {
            let p1 = Vector3::new(x, -y, z);
            let p2 = Vector3::new(x, y, z);
            lattice.add_beam(p1, p2, beam, beam);

            let p1 = Vector3::new(-x, -y, z);
            let p2 = Vector3::new(-x, y, z);
            lattice.add_beam(p1, p2, beam, beam);

            x += dx;
        }

        Voxels::from_lattice(&lattice)
    }

    /// Construct the full heat exchanger voxel geometry.
    ///
    /// When `viewer_output_dir` is provided, the function will request a few screenshots (TGA)
    /// similar to the upstream C# demo.
    pub fn vox_construct(&self, viewer_output_dir: Option<&Path>) -> picogk::Result<Voxels> {
        let viewer = picogk::Library::viewer().ok();

        if let (Some(viewer), Some(dir)) = (viewer.as_ref(), viewer_output_dir) {
            let path = export_path(dir, ExportKind::Tga, "Screenshot_00");
            viewer.request_screen_shot(&path.to_string_lossy());
        }

        let vox_hot_corner = self.vox_get_turning_fins(Fluid::Hot)?;
        let vox_cool_corner = self.vox_get_turning_fins(Fluid::Cool)?;
        let mut vox_all_corner = vox_hot_corner;
        vox_all_corner.bool_add(&vox_cool_corner);

        let vox_hot_straight = self.vox_get_straight_fins(Fluid::Hot)?;
        let vox_cool_straight = self.vox_get_straight_fins(Fluid::Cool)?;
        let mut vox_all_straight = vox_hot_straight;
        vox_all_straight.bool_add(&vox_cool_straight);

        let mut vox_fins = vox_all_corner;
        vox_fins.bool_add(&vox_all_straight);

        let vox_structure = self.vox_get_outer_structure()?;

        let (mut vox_hot_void, vox_hot_splitters) = self.get_helical_void(Fluid::Hot)?;
        let (mut vox_cool_void, vox_cool_splitters) = self.get_helical_void(Fluid::Cool)?;

        vox_hot_void.bool_subtract(&vox_cool_void.vox_offset(self.wall_thickness_mm)?);
        vox_cool_void.bool_subtract(&vox_hot_void.vox_offset(self.wall_thickness_mm)?);

        let mut vox_inner_volume = vox_hot_void.duplicate()?;
        vox_inner_volume.bool_add(&vox_cool_void);

        let mut vox_splitters = vox_hot_splitters;
        vox_splitters.bool_add(&vox_cool_splitters);

        let mut vox_outer_volume = vox_inner_volume.vox_offset(0.9)?;

        let (mut vox_flange, vox_screw_holes, _vox_screw_cutters) = self.get_flange()?;
        vox_flange.fillet(5.0);
        vox_flange.smoothen(0.5);

        vox_outer_volume.bool_add(&vox_flange);
        vox_outer_volume.bool_add(&self.vox_get_io_supports()?);
        vox_outer_volume.fillet(5.0);
        vox_outer_volume.smoothen(0.5);

        self.add_centre_piece(&mut vox_outer_volume)?;

        vox_outer_volume.bool_add(&vox_structure);
        vox_outer_volume.bool_subtract(&vox_screw_holes);
        vox_outer_volume.project_z_slice(4.0, -4.0);
        vox_outer_volume.bool_subtract(&self.vox_get_print_web()?);

        let mut vox_result = vox_outer_volume.vox_bool_subtract(&vox_inner_volume)?;
        vox_result.bool_add(&vox_fins);
        vox_result.bool_add(&vox_splitters);
        vox_result.bool_intersect(&self.bounding);

        let vox_threads = self.vox_get_io_threads()?;
        vox_result.bool_add(&vox_threads);
        vox_result.bool_subtract(&self.vox_get_io_cuts()?);

        if let (Some(viewer), Some(dir)) = (viewer.as_ref(), viewer_output_dir) {
            let path = export_path(dir, ExportKind::Tga, "Screenshot_09");
            shapekernel::uf::wait(0.1);
            viewer.remove_all_objects();
            shapekernel::uf::wait(0.1);
            viewer.request_screen_shot(&path.to_string_lossy());
        }

        Ok(vox_result)
    }
}
