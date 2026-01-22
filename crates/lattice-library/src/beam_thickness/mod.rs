use nalgebra::Vector3;

use crate::unit_cells::UnitCell;

mod boundary_beam_thickness;
mod cell_based_beam_thickness;
mod constant_beam_thickness;
mod global_func_beam_thickness;

pub use boundary_beam_thickness::BoundaryBeamThickness;
pub use cell_based_beam_thickness::CellBasedBeamThickness;
pub use constant_beam_thickness::ConstantBeamThickness;
pub use global_func_beam_thickness::GlobalFuncBeamThickness;

/// Beam thickness interface (C# `IBeamThickness` equivalent).
pub trait BeamThickness {
    /// Beam thickness (diameter) at a point in space (mm).
    fn beam_thickness(&mut self, pt: Vector3<f32>) -> picogk::Result<f32>;

    /// Update the thickness object with a new unit cell context.
    fn update_cell(&mut self, _cell: &dyn UnitCell) -> picogk::Result<()> {
        Ok(())
    }

    /// Provide the bounding voxels used by boundary-aware thickness models.
    fn set_bounding_voxels(&mut self, _voxels: &picogk::Voxels) -> picogk::Result<()> {
        Ok(())
    }
}
