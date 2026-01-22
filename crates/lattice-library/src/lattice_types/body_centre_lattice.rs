use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;
use crate::lattice_types::LatticeType;
use crate::unit_cells::UnitCell;

/// Body-centred lattice: connect each corner to the cell center.
#[derive(Debug, Default, Clone, Copy)]
pub struct BodyCentreLattice;

impl BodyCentreLattice {
    pub fn new() -> Self {
        Self
    }
}

impl LatticeType for BodyCentreLattice {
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
                "BodyCentreLattice only supports unit cells with 8 corners".to_string(),
            ));
        }

        let c = cell.cell_center();
        for &p in corners {
            add_beam(lattice, p, c, beam_thickness, sub_samples)?;
        }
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
