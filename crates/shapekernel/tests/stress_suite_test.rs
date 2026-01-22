#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::BBox3;
use shapekernel::prelude::*;

fn assert_bbox_finite_non_empty(bbox: BBox3) {
    let min = bbox.min();
    let max = bbox.max();

    for v in [min.x, min.y, min.z, max.x, max.y, max.z] {
        assert!(v.is_finite());
    }

    assert!(min.x <= max.x);
    assert!(min.y <= max.y);
    assert!(min.z <= max.z);
}

fn assert_bbox_size_approx(bbox: BBox3, expected_size: Vector3<f32>, tol: f32) {
    let min = bbox.min();
    let max = bbox.max();
    let size = max - min;

    assert!((size.x - expected_size.x).abs() <= tol);
    assert!((size.y - expected_size.y).abs() <= tol);
    assert!((size.z - expected_size.z).abs() <= tol);
}

fn assert_close(a: f32, b: f32, rel_tol: f32) {
    let scale = a.abs().max(b.abs()).max(1.0);
    assert!((a - b).abs() <= rel_tol * scale);
}

#[test]
#[ignore]
fn stress_base_shapes_properties_are_stable() -> picogk::Result<()> {
    let voxel_size_mm = 1.0f32;
    let _lib = picogk::Library::init(voxel_size_mm)?;

    // The tolerances are intentionally loose: voxelization and meshing can shift by a small
    // multiple of the voxel size across platforms / versions.
    let bbox_tol = 6.0 * voxel_size_mm;
    let vol_rel_tol = 1e-3;

    // Sphere (centered at origin).
    {
        let radius = 20.0f32;
        let sphere = BaseSphere::new(LocalFrame::with_position(Vector3::zeros()), radius);

        let vox_a = sphere.vox_construct()?;
        let vox_b = sphere.vox_construct()?;

        assert!(vox_a.is_valid());
        assert!(vox_b.is_valid());

        let (vol_a, bbox_a) = vox_a.calculate_properties();
        let (vol_b, bbox_b) = vox_b.calculate_properties();

        assert!(vol_a.is_finite() && vol_a > 0.0);
        assert!(vol_b.is_finite() && vol_b > 0.0);
        assert_close(vol_a, vol_b, vol_rel_tol);

        assert_bbox_finite_non_empty(bbox_a);
        assert_bbox_finite_non_empty(bbox_b);

        let expected = Vector3::new(2.0 * radius, 2.0 * radius, 2.0 * radius);
        assert_bbox_size_approx(bbox_a, expected, bbox_tol);
        assert_bbox_size_approx(bbox_b, expected, bbox_tol);
    }

    // Box (spans [0..length] along +Z by design).
    {
        let length = 30.0f32;
        let width = 10.0f32;
        let depth = 15.0f32;
        let b = BaseBox::new(
            LocalFrame::with_position(Vector3::zeros()),
            length,
            width,
            depth,
        );

        let vox_a = b.vox_construct()?;
        let vox_b = b.vox_construct()?;

        assert!(vox_a.is_valid());
        assert!(vox_b.is_valid());

        let (vol_a, bbox_a) = vox_a.calculate_properties();
        let (vol_b, bbox_b) = vox_b.calculate_properties();

        assert!(vol_a.is_finite() && vol_a > 0.0);
        assert!(vol_b.is_finite() && vol_b > 0.0);
        assert_close(vol_a, vol_b, vol_rel_tol);

        assert_bbox_finite_non_empty(bbox_a);
        assert_bbox_finite_non_empty(bbox_b);

        let expected = Vector3::new(width, depth, length);
        assert_bbox_size_approx(bbox_a, expected, bbox_tol);
        assert_bbox_size_approx(bbox_b, expected, bbox_tol);
    }

    // Pipe (spans [0..length] along +Z).
    {
        let length = 40.0f32;
        let inner_r = 8.0f32;
        let outer_r = 10.0f32;
        let pipe = BasePipe::new(
            LocalFrame::with_position(Vector3::zeros()),
            length,
            inner_r,
            outer_r,
        );

        let vox_a = pipe.vox_construct()?;
        let vox_b = pipe.vox_construct()?;

        assert!(vox_a.is_valid());
        assert!(vox_b.is_valid());

        let (vol_a, bbox_a) = vox_a.calculate_properties();
        let (vol_b, bbox_b) = vox_b.calculate_properties();

        assert!(vol_a.is_finite() && vol_a > 0.0);
        assert!(vol_b.is_finite() && vol_b > 0.0);
        assert_close(vol_a, vol_b, vol_rel_tol);

        assert_bbox_finite_non_empty(bbox_a);
        assert_bbox_finite_non_empty(bbox_b);

        let expected = Vector3::new(2.0 * outer_r, 2.0 * outer_r, length);
        assert_bbox_size_approx(bbox_a, expected, bbox_tol);
        assert_bbox_size_approx(bbox_b, expected, bbox_tol);
    }

    Ok(())
}
