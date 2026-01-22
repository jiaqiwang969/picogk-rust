#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{ColorFloat, Library, Mesh, TempFolder, Voxels};
use shapekernel::visualizations::{LinearColorScale2D, MeshPainter};

/// End-to-end sanity check (kept opt-in because it writes files and is heavier than unit tests).
#[test]
#[ignore]
fn mesh_painter_overhang_roundtrip_stl() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    // Real mesh from voxelization (exercises Voxels -> Mesh -> MeshPainter pipeline).
    let vox = Voxels::sphere(Vector3::zeros(), 15.0)?;
    let mesh = vox.as_mesh()?;

    let scale = LinearColorScale2D::new(
        ColorFloat::gray(0.0, 1.0),
        ColorFloat::gray(1.0, 1.0),
        0.0,
        90.0,
    );
    let parts = MeshPainter::split_overhang_angle(&mesh, &scale, false, 10)?;

    let tmp = TempFolder::new()?;
    for (i, (m, _)) in parts.iter().enumerate() {
        if m.triangle_count() == 0 {
            continue;
        }
        let path = tmp.path().join(format!("mesh_painter_overhang_{i:02}.stl"));
        m.save_stl(&path)?;

        let loaded = Mesh::load_stl(&path)?;
        assert!(loaded.is_valid());
        assert_eq!(loaded.triangle_count(), m.triangle_count());
    }

    Ok(())
}
