use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    std::fs::create_dir_all("output")?;

    // Step 1: define bounding object
    let bounding = BaseSphere::new(LocalFrame::new(), 50.0).vox_construct()?;

    // Step 2: define class for CellArray
    let noise_level = 0.2;
    let cell_array = RegularCellArray::new(&bounding, 20.0, 20.0, 20.0, noise_level);

    // Step 3: define class for LatticeType
    let lattice_type = BodyCentreLattice::new();

    // Step 4: define class for BeamThickness
    let mut beam_thickness = CellBasedBeamThickness::new(1.0, 4.0);
    beam_thickness.set_bounding_voxels(&bounding)?;

    // Step 5: generate final lattice geometry from three components
    let mut vox_lattice =
        vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 5)?;

    // Step 6: post-processing (matches C# example)
    vox_lattice.fillet(1.0);
    vox_lattice.bool_intersect(&bounding);

    // Step 7: export
    let mesh = vox_lattice.as_mesh()?;
    mesh.save_stl("output/regular_task_lattice.stl")?;

    let (vol, bbox) = vox_lattice.calculate_properties();
    println!("regular_task: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
