use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    let mut vox_all = {
        let overhang_deg = 45.0;
        let extend_both = false;
        let length = 50.0;
        let radius = 5.0;
        let frame = LocalFrame::with_z(Vector3::new(-50.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        shape.vox_construct()?
    };

    {
        let overhang_deg = 30.0;
        let extend_both = true;
        let length = 50.0;
        let radius = 10.0;
        let frame = LocalFrame::with_z(Vector3::new(0.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        vox_all.bool_add(&shape.vox_construct()?);
    }

    {
        let overhang_deg = 60.0;
        let extend_both = true;
        let length = 50.0;
        let radius = 5.0;
        let frame = LocalFrame::with_z(Vector3::new(50.0, 0.0, 0.0), Vector3::y());
        let shape = LatticeManifold::new(frame, length, radius, overhang_deg, extend_both, 0.1);
        vox_all.bool_add(&shape.vox_construct()?);
    }

    let mesh = vox_all.as_mesh()?;
    mesh.save_stl("output/lattice_manifold_showcase.stl")?;

    let (vol, bbox) = vox_all.calculate_properties();
    println!("lattice_manifold_showcase: volume_mm3={vol:.3} bbox={bbox:?}");

    Ok(())
}
