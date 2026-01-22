use std::sync::Arc;

use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: define bounding object
    let bx = BaseBox::new(LocalFrame::new(), 50.0, 50.0, 50.0);
    let bounding = bx.vox_construct()?;

    // Step 2: define random deformation field
    let deformation_amplitude = 8.0;
    let underlaying_grid_size = 20.0;
    let mut bbox = bounding.bounding_box();
    bbox.grow(deformation_amplitude + 0.2);
    let field = Arc::new(RandomDeformationField::new(
        bbox,
        underlaying_grid_size,
        -deformation_amplitude,
        deformation_amplitude,
    ));

    // Step 3: define implicit TPMS preset
    let unit_size_mm = 10.0;
    let wall_thickness_mm = 0.5;
    let implicit = ImplicitRandomizedSchwarzPrimitive::new(unit_size_mm, wall_thickness_mm, field);

    // Step 4: generate final implicit geometry
    let vox = bounding.vox_intersect_implicit(&implicit)?;

    // Step 5: export
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/implicit_random_task.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("implicit_random_task: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
