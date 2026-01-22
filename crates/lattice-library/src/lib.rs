//! LEAP71 LatticeLibrary (Rust)
//!
//! This crate ports the LEAP71 LatticeLibrary from C# to Rust, building on top
//! of the Rust `shapekernel` crate and the Rust `picogk` geometry kernel.

pub mod beam_thickness;
pub mod cell_arrays;
pub mod implicit_library;
pub mod lattice_types;
pub mod unit_cells;
pub mod workflow;

pub use beam_thickness::{
    BeamThickness, BoundaryBeamThickness, CellBasedBeamThickness, ConstantBeamThickness,
    GlobalFuncBeamThickness,
};
pub use cell_arrays::{
    CellArray, ConformalCellArray, ConformalShowcaseShapes, RegularCellArray, RegularUnitCell,
};
pub use implicit_library::*;
pub use lattice_types::{BodyCentreLattice, LatticeType, OctahedronLattice, RandomSplineLattice};
pub use unit_cells::{CuboidCell, UnitCell};
pub use workflow::{lat_get_final_lattice_geometry, vox_get_final_lattice_geometry};

/// Convenience imports for typical LatticeLibrary usage.
pub mod prelude {
    pub use crate::beam_thickness::{
        BeamThickness, BoundaryBeamThickness, CellBasedBeamThickness, ConstantBeamThickness,
        GlobalFuncBeamThickness,
    };
    pub use crate::cell_arrays::{
        CellArray, ConformalCellArray, ConformalShowcaseShapes, RegularCellArray, RegularUnitCell,
    };
    pub use crate::implicit_library::*;
    pub use crate::lattice_types::{
        BodyCentreLattice, LatticeType, OctahedronLattice, RandomSplineLattice,
    };
    pub use crate::unit_cells::{CuboidCell, UnitCell};
    pub use crate::workflow::{lat_get_final_lattice_geometry, vox_get_final_lattice_geometry};

    pub use nalgebra::Vector3;
    pub use picogk::{Library, Result, Voxels};
    pub use shapekernel::prelude::*;
}
