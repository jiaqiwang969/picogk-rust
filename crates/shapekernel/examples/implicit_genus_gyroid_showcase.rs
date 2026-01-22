use nalgebra::Vector3;
use picogk::{BBox3, Library};
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    // Note: The original C# example recommends 0.01mm voxel size; use a coarser size for runtime.
    let _lib = Library::init(0.05)?;
    std::fs::create_dir_all("output")?;

    let gap = 0.3f32;
    let extent = 2.5f32;

    let genus = ImplicitGenus::new(gap);
    let bbox = BBox3::new(
        1.2 * Vector3::new(-extent, -extent, -extent + 1.5),
        1.2 * Vector3::new(extent, extent, extent - 1.5),
    );

    let vox_genus = picogk::Voxels::from_implicit_with_bounds(&genus, bbox)?;

    let pattern = ImplicitGyroid::new(1.0, 0.5);
    let vox_gyroid_genus = vox_genus.vox_intersect_implicit(&pattern)?;

    shapekernel::sh::export_voxels_to_stl(&vox_gyroid_genus, "output/implicit_gyroid_genus.stl")?;
    shapekernel::sh::export_voxels_to_stl(&vox_genus, "output/implicit_genus.stl")?;

    Ok(())
}
