use crate::beam_thickness::BeamThickness;
use crate::cell_arrays::CellArray;
use crate::lattice_types::LatticeType;

/// Combine cell array, lattice type, and beam thickness distribution into a final lattice object.
pub fn lat_get_final_lattice_geometry(
    cell_array: &dyn CellArray,
    lattice_type: &dyn LatticeType,
    beam_thickness: &mut dyn BeamThickness,
    sub_samples: u32,
) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    for cell in cell_array.unit_cells() {
        beam_thickness.update_cell(cell.as_ref())?;
        lattice_type.add_cell(&mut lattice, cell.as_ref(), beam_thickness, sub_samples)?;
    }
    Ok(lattice)
}

/// Combine cell array, lattice type, and beam thickness distribution into a voxel field.
pub fn vox_get_final_lattice_geometry(
    cell_array: &dyn CellArray,
    lattice_type: &dyn LatticeType,
    beam_thickness: &mut dyn BeamThickness,
    sub_samples: u32,
) -> picogk::Result<picogk::Voxels> {
    let lattice =
        lat_get_final_lattice_geometry(cell_array, lattice_type, beam_thickness, sub_samples)?;
    picogk::Voxels::from_lattice(&lattice)
}
