use nalgebra::{Vector2, Vector3};
use shapekernel::utils::vec_operations;

#[test]
fn vec_operations_theta_matches_atan2() {
    let p = Vector3::new(1.0, 0.0, 1.0);
    let theta = vec_operations::theta(p);
    assert!((theta - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
}

#[test]
fn vec_operations_set_phi_rotates_in_xy() {
    let p = Vector3::new(1.0, 0.0, 2.0);
    let q = vec_operations::set_phi(p, std::f32::consts::FRAC_PI_2);
    assert!((q - Vector3::new(0.0, 1.0, 2.0)).norm() < 1e-6);
}

#[test]
fn vec_operations_rotate_around_z_with_origin_works() {
    let origin = Vector3::new(1.0, 1.0, 0.0);
    let p = Vector3::new(2.0, 1.0, 0.0);
    let q = vec_operations::rotate_around_z_with_origin(p, std::f32::consts::FRAC_PI_2, origin);
    assert!((q - Vector3::new(1.0, 2.0, 0.0)).norm() < 1e-6);
}

#[test]
fn vec_operations_signed_angle_matches_csharp_convention() {
    let a = Vector3::x();
    let b = Vector3::y();
    let ref_n = Vector3::z();
    let theta = vec_operations::signed_angle_between(a, b, ref_n);
    // C# implementation returns -PI/2 for (A=x, B=y, refNormal=z).
    assert!((theta + std::f32::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn vec_operations_conversions_2d_3d_roundtrip() {
    let v2 = Vector2::new(1.0, 2.0);
    let v3 = vec_operations::to_3d(v2, 3.0);
    assert_eq!(v3, Vector3::new(1.0, 2.0, 3.0));
    let back = vec_operations::to_2d(v3);
    assert_eq!(back, v2);
}

#[test]
fn vec_operations_cylindrical_interpolation_matches_reference() {
    let p1 = Vector3::new(1.0, 0.0, 0.0);
    let p2 = Vector3::new(0.0, 1.0, 1.0);
    let mid = vec_operations::cylindrical_interpolation(p1, p2, 0.5, Vector3::zeros());
    let expected = Vector3::new(
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
        0.5,
    );
    assert!((mid - expected).norm() < 1e-5);
}

#[test]
fn vec_operations_spherical_interpolation_matches_reference() {
    let p1 = Vector3::new(1.0, 0.0, 0.0);
    let p2 = Vector3::new(0.0, 1.0, 0.0);
    let mid = vec_operations::spherical_interpolation(p1, p2, 0.5, Vector3::zeros());
    let expected = Vector3::new(
        std::f32::consts::FRAC_1_SQRT_2,
        std::f32::consts::FRAC_1_SQRT_2,
        0.0,
    );
    assert!((mid - expected).norm() < 1e-5);
}
