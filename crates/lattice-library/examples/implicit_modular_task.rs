use std::sync::Arc;

use picogk::Library;

use lattice_library::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: define bounding object
    let pipe = BasePipe::new(LocalFrame::new(), 50.0, 20.0, 50.0);
    let bounding = pipe.vox_construct()?;

    // Step 2: raw TPMS pattern
    let raw_tpms: Arc<dyn RawTPMSPattern> = Arc::new(RawTransitionTPMSPattern::default());

    // Step 3: coordinate transformation
    let trafo: Arc<dyn CoordinateTrafo> = Arc::new(ScaleTrafo::new(10.0, 10.0, 10.0));

    // Step 4: splitting logic
    let splitting: Arc<dyn SplittingLogic> = Arc::new(FullWallLogic);

    // Step 5: wall thickness distribution
    let wall: Arc<dyn WallThickness> = Arc::new(ConstantWallThickness::new(0.5));

    // Step 6: compose modular implicit
    let implicit = ImplicitModular::new(raw_tpms, wall, trafo, splitting);

    // Step 7: generate final implicit geometry
    let vox = bounding.vox_intersect_implicit(&implicit)?;

    // Step 8: export
    let mesh = vox.as_mesh()?;
    mesh.save_stl("output/implicit_modular_task.stl")?;

    let (vol, bbox) = vox.calculate_properties();
    println!("implicit_modular_task: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
