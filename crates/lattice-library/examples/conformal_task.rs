use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output")?;

    // Step 1: define base shape to conform to
    let shape = ConformalShowcaseShapes::box_01();
    let bounding = shape.vox_construct()?;

    // Step 2: define class for CellArray
    let cell_array = ConformalCellArray::from_box(&shape, 6, 8, 15);

    // Step 3: define class for LatticeType
    let lattice_type = BodyCentreLattice::new();

    // Step 4: define class for BeamThickness
    let mut beam_thickness = CellBasedBeamThickness::new(2.0, 0.1);
    beam_thickness.set_bounding_voxels(&bounding)?;

    // Step 5: generate final lattice geometry from three components
    let mut vox_lattice =
        vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 5)?;

    // Step 6: post-processing
    vox_lattice.fillet(0.5);
    vox_lattice.bool_intersect(&bounding);

    // Step 7: export
    let mesh = vox_lattice.as_mesh()?;
    mesh.save_stl("output/conformal_task_lattice.stl")?;

    let (vol, bbox) = vox_lattice.calculate_properties();
    println!("conformal_task: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
