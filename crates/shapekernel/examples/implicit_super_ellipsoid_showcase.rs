use nalgebra::Vector3;
use picogk::{BBox3, Library};
use shapekernel::prelude::*;

fn main() -> picogk::Result<()> {
    // Note: The original C# example recommends 0.01mm voxel size; use a coarser size for runtime.
    let _lib = Library::init(0.05)?;
    std::fs::create_dir_all("output")?;

    let ax = 1.0f32;
    let ay = 1.0f32;
    let az = 1.0f32;

    let cases = [
        (
            Vector3::new(0.0, 0.0, 0.0),
            3.0f32,
            0.25f32,
            "implicit_superellipsoid_0.stl",
        ),
        (
            Vector3::new(-4.0, 0.0, 0.0),
            1.5f32,
            1.5f32,
            "implicit_superellipsoid_1.stl",
        ),
        (
            Vector3::new(4.0, 0.0, 0.0),
            0.25f32,
            0.25f32,
            "implicit_superellipsoid_2.stl",
        ),
    ];

    let mut combined: Option<picogk::Voxels> = None;

    for (centre, e1, e2, file_name) in cases {
        let sdf = ImplicitSuperEllipsoid::new(centre, ax, ay, az, e1, e2);

        let bbox = BBox3::new(
            Vector3::new(-ax - centre.x, -ay - centre.y, -az - centre.z),
            Vector3::new(ax - centre.x, ay - centre.y, az - centre.z),
        );

        let vox = picogk::Voxels::from_implicit_with_bounds(&sdf, bbox)?;
        shapekernel::sh::export_voxels_to_stl(&vox, format!("output/{file_name}"))?;

        if let Some(ref mut acc) = combined {
            acc.bool_add(&vox);
        } else {
            combined = Some(vox);
        }
    }

    let combined = combined.expect("combined initialized");
    shapekernel::sh::export_voxels_to_stl(
        &combined,
        "output/implicit_superellipsoid_showcase.stl",
    )?;

    Ok(())
}
