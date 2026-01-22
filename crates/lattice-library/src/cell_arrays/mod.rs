use crate::unit_cells::UnitCell;

pub mod conformal_cell_array;
pub mod regular_cell_array;

pub use conformal_cell_array::{ConformalCellArray, ConformalShowcaseShapes};
pub use regular_cell_array::{RegularCellArray, RegularUnitCell};

/// Cell array interface (C# `ICellArray` equivalent).
pub trait CellArray {
    fn unit_cells(&self) -> &[Box<dyn UnitCell>];
}
