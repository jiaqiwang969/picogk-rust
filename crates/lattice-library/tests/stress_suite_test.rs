#![cfg(not(feature = "no-native"))]

use lattice_library::prelude::*;

fn assert_bbox_finite_non_empty(bbox: picogk::BBox3) {
    let min = bbox.min();
    let max = bbox.max();
    for v in [min.x, min.y, min.z, max.x, max.y, max.z] {
        assert!(v.is_finite());
    }
    assert!(min.x <= max.x);
    assert!(min.y <= max.y);
    assert!(min.z <= max.z);
}

fn assert_close(a: f32, b: f32, rel_tol: f32) {
    let scale = a.abs().max(b.abs()).max(1.0);
    assert!((a - b).abs() <= rel_tol * scale);
}

#[test]
#[ignore]
fn stress_lattice_workflow_is_stable() -> picogk::Result<()> {
    let voxel_size_mm = 1.0f32;
    let _lib = Library::init(voxel_size_mm)?;

    let cell_array = RegularUnitCell::new(20.0, 20.0, 20.0, 0.0);
    let lattice_type = BodyCentreLattice::new();
    let mut beam_thickness = ConstantBeamThickness::new(2.0);

    let vox_a = vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 2)?;
    let vox_b = vox_get_final_lattice_geometry(&cell_array, &lattice_type, &mut beam_thickness, 2)?;

    assert!(vox_a.is_valid());
    assert!(vox_b.is_valid());

    let (vol_a, bbox_a) = vox_a.calculate_properties();
    let (vol_b, bbox_b) = vox_b.calculate_properties();

    assert!(vol_a.is_finite() && vol_a > 0.0);
    assert!(vol_b.is_finite() && vol_b > 0.0);
    assert_close(vol_a, vol_b, 1e-3);

    assert_bbox_finite_non_empty(bbox_a);
    assert_bbox_finite_non_empty(bbox_b);

    // Sanity: the result should at least cover the unit cell extents roughly, plus some margin
    // for beam thickness.
    let min = bbox_a.min();
    let max = bbox_a.max();
    let size = max - min;
    assert!(size.x > 10.0 && size.x < 60.0);
    assert!(size.y > 10.0 && size.y < 60.0);
    assert!(size.z > 10.0 && size.z < 60.0);

    // Ensure the lattice is not wildly offset from the origin (the unit cell is centered on XY).
    let center = 0.5 * (min + max);
    assert!(center.x.abs() < 30.0);
    assert!(center.y.abs() < 30.0);
    assert!(center.z.is_finite());

    Ok(())
}
