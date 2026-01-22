use nalgebra::Vector3;

pub mod cuboid_cell;

pub use cuboid_cell::CuboidCell;

/// Unit cell interface (C# `IUnitCell` equivalent).
pub trait UnitCell {
    /// Corner points of the cell.
    fn corner_points(&self) -> &[Vector3<f32>];

    /// Center point of the cell.
    fn cell_center(&self) -> Vector3<f32>;

    /// Axis-aligned bounding box of the cell.
    fn cell_bounding(&self) -> picogk::BBox3;

    /// Optional viewer preview helper.
    ///
    /// This requires a PicoGK viewer (created via `picogk::Library::go(...)`).
    fn preview_unit_cell(&self) -> picogk::Result<()> {
        Ok(())
    }
}
