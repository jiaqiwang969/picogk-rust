use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: define bounding object
    let pipe = BasePipe::new(LocalFrame::new(), 50.0, 20.0, 50.0);
    let bounding = pipe.vox_construct()?;

    // Step 2: define implicit TPMS preset
    let unit_size_mm = 10.0;
    let wall_thickness_mm = 0.5;
    let samples_per_round = 16;
    let implicit = ImplicitRadialGyroid::new(samples_per_round, unit_size_mm, wall_thickness_mm);

    // Step 3: generate final implicit geometry
    let vox = bounding.vox_intersect_implicit(&implicit)?;

    // Step 4: export
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/implicit_radial_task.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("implicit_radial_task: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
