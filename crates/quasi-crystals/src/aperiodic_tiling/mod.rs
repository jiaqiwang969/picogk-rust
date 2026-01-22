//! Aperiodic tilings (Penrose patterns) and icosahedral quasi-crystals.

pub mod icosehedral_face;
pub mod penrose_pattern;
pub mod quasi_crystal;
pub mod quasi_tile;
pub mod quasi_tile_inflation;
pub mod quasi_tile_types;
pub mod rhombic_tile;
pub mod robinson_triangle;

pub mod prelude {
    pub use super::icosehedral_face::{IcosehedralFace, IcosehedralFaceDef, IcosehedralFaceType};
    pub use super::penrose_pattern::PenrosePattern;
    pub use super::quasi_crystal::QuasiCrystal;
    pub use super::quasi_tile::{QuasiTile, QuasiTilePreviewFace};
    pub use super::quasi_tile_inflation::inflated_face as inflate_quasi_face;
    pub use super::quasi_tile_types::{quasi_tile_01, quasi_tile_02, quasi_tile_03, quasi_tile_04};
    pub use super::rhombic_tile::{LargeRhombicTile, SmallRhombicTile, SubDTile};
    pub use super::robinson_triangle::RobinsonTriangle;
}
