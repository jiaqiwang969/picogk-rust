use crate::beam_thickness::BeamThickness;
use crate::unit_cells::UnitCell;

mod body_centre_lattice;
mod octahedron_lattice;
mod random_spline_lattice;

pub use body_centre_lattice::BodyCentreLattice;
pub use octahedron_lattice::OctahedronLattice;
pub use random_spline_lattice::RandomSplineLattice;

/// Lattice type interface (C# `ILatticeType` equivalent).
pub trait LatticeType {
    fn add_cell(
        &self,
        lattice: &mut picogk::Lattice,
        cell: &dyn UnitCell,
        beam_thickness: &mut dyn BeamThickness,
        sub_samples: u32,
    ) -> picogk::Result<()>;
}
