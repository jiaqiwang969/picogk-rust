use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;
use crate::lattice_types::LatticeType;
use crate::unit_cells::UnitCell;

/// Octahedron lattice: connect adjacent face centres of a cuboid cell.
#[derive(Debug, Default, Clone, Copy)]
pub struct OctahedronLattice;

impl OctahedronLattice {
    pub fn new() -> Self {
        Self
    }
}

impl LatticeType for OctahedronLattice {
    fn add_cell(
        &self,
        lattice: &mut picogk::Lattice,
        cell: &dyn UnitCell,
        beam_thickness: &mut dyn BeamThickness,
        sub_samples: u32,
    ) -> picogk::Result<()> {
        let corners = cell.corner_points();
        if corners.len() != 8 {
            return Err(picogk::Error::InvalidParameter(
                "OctahedronLattice only supports unit cells with 8 corners".to_string(),
            ));
        }

        let p0 = corners[0];
        let p1 = corners[1];
        let p2 = corners[2];
        let p3 = corners[3];
        let p4 = corners[4];
        let p5 = corners[5];
        let p6 = corners[6];
        let p7 = corners[7];

        let lower_face = 0.25 * (p0 + p1 + p2 + p3);
        let upper_face = 0.25 * (p4 + p5 + p6 + p7);
        let forward_face = 0.25 * (p4 + p5 + p0 + p1);
        let right_face = 0.25 * (p6 + p5 + p2 + p1);
        let backward_face = 0.25 * (p6 + p7 + p2 + p3);
        let left_face = 0.25 * (p4 + p7 + p0 + p3);

        // beam connecting logic
        add_beam(lattice, lower_face, right_face, beam_thickness, sub_samples)?;
        add_beam(lattice, lower_face, left_face, beam_thickness, sub_samples)?;
        add_beam(
            lattice,
            lower_face,
            forward_face,
            beam_thickness,
            sub_samples,
        )?;
        add_beam(
            lattice,
            lower_face,
            backward_face,
            beam_thickness,
            sub_samples,
        )?;

        add_beam(lattice, upper_face, right_face, beam_thickness, sub_samples)?;
        add_beam(lattice, upper_face, left_face, beam_thickness, sub_samples)?;
        add_beam(
            lattice,
            upper_face,
            forward_face,
            beam_thickness,
            sub_samples,
        )?;
        add_beam(
            lattice,
            upper_face,
            backward_face,
            beam_thickness,
            sub_samples,
        )?;

        add_beam(
            lattice,
            forward_face,
            right_face,
            beam_thickness,
            sub_samples,
        )?;
        add_beam(
            lattice,
            forward_face,
            left_face,
            beam_thickness,
            sub_samples,
        )?;
        add_beam(
            lattice,
            backward_face,
            right_face,
            beam_thickness,
            sub_samples,
        )?;
        add_beam(
            lattice,
            backward_face,
            left_face,
            beam_thickness,
            sub_samples,
        )?;

        Ok(())
    }
}

fn add_beam(
    lattice: &mut picogk::Lattice,
    p0: Vector3<f32>,
    p1: Vector3<f32>,
    beam_thickness: &mut dyn BeamThickness,
    sub_samples: u32,
) -> picogk::Result<()> {
    let n = sub_samples.max(2);
    if n == 2 {
        let r0 = 0.5 * beam_thickness.beam_thickness(p0)?;
        let r1 = 0.5 * beam_thickness.beam_thickness(p1)?;
        lattice.add_beam(p0, p1, r0, r1);
        return Ok(());
    }

    let denom = (n - 1) as f32;
    for i in 1..n {
        let t0 = (i - 1) as f32 / denom;
        let t1 = i as f32 / denom;
        let q0 = p0 + t0 * (p1 - p0);
        let q1 = p0 + t1 * (p1 - p0);
        let r0 = 0.5 * beam_thickness.beam_thickness(q0)?;
        let r1 = 0.5 * beam_thickness.beam_thickness(q1)?;
        lattice.add_beam(q0, q1, r0, r1);
    }
    Ok(())
}
