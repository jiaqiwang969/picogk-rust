use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;
use crate::lattice_types::LatticeType;
use crate::unit_cells::UnitCell;

/// Random spline lattice: connect random corners through a noisy center point.
#[derive(Debug, Clone, Copy)]
pub struct RandomSplineLattice {
    passes: u32,
}

impl Default for RandomSplineLattice {
    fn default() -> Self {
        Self { passes: 1 }
    }
}

impl RandomSplineLattice {
    /// `passes` controls how many random connections per corner are created.
    pub fn new(passes: u32) -> Self {
        Self {
            passes: passes.max(1),
        }
    }
}

impl LatticeType for RandomSplineLattice {
    fn add_cell(
        &self,
        lattice: &mut picogk::Lattice,
        cell: &dyn UnitCell,
        beam_thickness: &mut dyn BeamThickness,
        _sub_samples: u32,
    ) -> picogk::Result<()> {
        let bbox = cell.cell_bounding();
        let size = bbox.size();
        let dx = size.x;
        let dy = size.y;
        let dz = size.z;

        let corners = cell.corner_points();
        if corners.len() < 2 {
            return Ok(());
        }

        for _ in 0..self.passes {
            for i in 0..corners.len() {
                let mut j;
                loop {
                    j = (shapekernel::uf::random_linear(0.0, corners.len() as f32) as usize)
                        .min(corners.len() - 1);
                    if j != i {
                        break;
                    }
                }

                let mid = cell.cell_center() + noise_vec(dx, dy, dz);
                let control_points = vec![corners[i], mid, corners[j]];
                let points = shapekernel::utils::spline_operations::nurb_spline(control_points, 20);
                add_polyline(lattice, &points, beam_thickness)?;
            }
        }

        Ok(())
    }
}

fn noise_vec(dx: f32, dy: f32, dz: f32) -> Vector3<f32> {
    Vector3::new(
        shapekernel::uf::random_linear(-0.3 * dx, 0.3 * dx),
        shapekernel::uf::random_linear(-0.3 * dy, 0.3 * dy),
        shapekernel::uf::random_linear(-0.3 * dz, 0.3 * dz),
    )
}

fn add_polyline(
    lattice: &mut picogk::Lattice,
    points: &[Vector3<f32>],
    beam_thickness: &mut dyn BeamThickness,
) -> picogk::Result<()> {
    for w in points.windows(2) {
        let p0 = w[0];
        let p1 = w[1];
        let r0 = 0.5 * beam_thickness.beam_thickness(p0)?;
        let r1 = 0.5 * beam_thickness.beam_thickness(p1)?;
        lattice.add_beam(p0, p1, r0, r1);
    }
    Ok(())
}
