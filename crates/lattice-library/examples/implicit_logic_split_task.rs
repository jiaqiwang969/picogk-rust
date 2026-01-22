use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: define bounding object
    let bx = BaseBox::new(LocalFrame::new(), 50.0, 50.0, 50.0);
    let bounding = bx.vox_construct()?;

    // Step 2: define implicit presets
    let unit_size_mm = 10.0;
    let wall_thickness_mm = 1.0;
    let implicit_01 = ImplicitSplitVoidGyroid::new(unit_size_mm, wall_thickness_mm, true);
    let implicit_02 = ImplicitSplitVoidGyroid::new(unit_size_mm, wall_thickness_mm, false);

    // Step 3: generate final implicit geometry
    let vox_01 = bounding.vox_intersect_implicit(&implicit_01)?;
    let vox_02 = bounding.vox_intersect_implicit(&implicit_02)?;

    // Step 4: export
    vox_01
        .as_mesh()?
        .save_stl("output/implicit_logic_split_task_01.stl")?;
    vox_02
        .as_mesh()?
        .save_stl("output/implicit_logic_split_task_02.stl")?;

    let (vol1, bbox1) = vox_01.calculate_properties();
    let (vol2, bbox2) = vox_02.calculate_properties();
    println!("implicit_logic_split_task_01: volume_mm3={vol1:.3} bbox={bbox1:?}");
    println!("implicit_logic_split_task_02: volume_mm3={vol2:.3} bbox={bbox2:?}");

    Ok(())
}
