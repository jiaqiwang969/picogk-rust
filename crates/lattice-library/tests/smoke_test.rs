use lattice_library::prelude::*;

#[test]
#[cfg(not(feature = "no-native"))]
fn regular_unit_cell_generates_voxels() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let cell_array = RegularUnitCell::new(20.0, 20.0, 20.0, 0.0);
    let lattice_type = BodyCentreLattice::new();
    let mut beam_thickness = ConstantBeamThickness::new(2.0);

    let vox = vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 2)?;
    assert!(vox.is_valid());
    let (vol, _bbox) = vox.calculate_properties();
    assert!(vol > 0.0);
    Ok(())
}

#[test]
fn conformal_cell_array_has_expected_cell_count() {
    let shape = ConformalShowcaseShapes::box_01();
    let cell_array = ConformalCellArray::from_box(&shape, 2, 3, 4);
    assert_eq!(cell_array.unit_cells().len(), 2 * 3 * 4);
}

#[test]
#[cfg(not(feature = "no-native"))]
fn boundary_beam_thickness_is_thicker_near_surface() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let bounding = Voxels::sphere(Vector3::zeros(), 50.0)?;
    let mut bt = BoundaryBeamThickness::new(1.0, 4.0);
    bt.set_bounding_voxels(&bounding)?;

    let t_center = bt.beam_thickness(Vector3::zeros())?;
    let t_near_surface = bt.beam_thickness(Vector3::new(49.0, 0.0, 0.0))?;

    assert!(t_near_surface > t_center);
    Ok(())
}
