use nalgebra::Vector3;
use picogk::{BBox3, Library};
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.2)?;
    std::fs::create_dir_all("output")?;

    let centre = Vector3::zeros();
    let radius = 10.0f32;
    let sphere = ImplicitSphere::new(centre, radius);
    let bbox = BBox3::new(
        1.2 * Vector3::new(-radius, -radius, -radius),
        1.2 * Vector3::new(radius, radius, radius),
    );

    // Render sphere
    let vox_sphere = picogk::Voxels::from_implicit_with_bounds(&sphere, bbox)?;

    // Intersect pattern
    let pattern = ImplicitGyroid::new(3.0, 1.0);
    let vox_gyroid_sphere = vox_sphere.vox_intersect_implicit(&pattern)?;

    // Export both (patterned + bounding)
    shapekernel::sh::export_voxels_to_stl(&vox_gyroid_sphere, "output/implicit_gyroid_sphere.stl")?;
    shapekernel::sh::export_voxels_to_stl(&vox_sphere, "output/implicit_sphere.stl")?;

    Ok(())
}
