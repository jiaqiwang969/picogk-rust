use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    // Step 1: Create a simple voxel shape and mesh it.
    let frame = LocalFrame::with_position(Vector3::new(0.0, 100.0, 0.0));
    let b = BaseBox::new(frame, 50.0, 40.0, 30.0);
    let vox = b.vox_construct()?;
    let mesh = vox.as_mesh()?;

    // Step 2: Apply a vertex-wise transformation.
    let axis = Vector3::z();
    let phi = 45.0 / 180.0 * std::f32::consts::PI;
    let mesh_trafo = shapekernel::utils::mesh_utility::mesh_apply_transformation(&mesh, |pt| {
        shapekernel::utils::vec_operations::rotate_around_axis(pt, phi, axis)
    })?;

    // Step 3: Voxelize transformed mesh and export.
    let vox_trafo = picogk::Voxels::from_mesh(&mesh_trafo)?;
    shapekernel::sh::export_voxels_to_stl(&vox, "output/mesh_trafo_original.stl")?;
    shapekernel::sh::export_voxels_to_stl(&vox_trafo, "output/mesh_trafo_transformed.stl")?;

    Ok(())
}
