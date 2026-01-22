use nalgebra::{Vector2, Vector3};
use picogk::Vector3Ext;

use crate::frames::LocalFrame;

/// Convert a 2D vector to 3D by adding a Z component.
pub fn to_3d(v: Vector2<f32>, z: f32) -> Vector3<f32> {
    Vector3::new(v.x, v.y, z)
}

/// Convert a 3D vector to 2D by dropping the Z component.
pub fn to_2d(v: Vector3<f32>) -> Vector2<f32> {
    Vector2::new(v.x, v.y)
}

/// Return an arbitrary unit vector orthogonal to `dir`.
pub fn orthogonal_dir(dir: Vector3<f32>) -> Vector3<f32> {
    let dir = dir.normalized();
    // Pick a non-parallel axis and cross.
    let mut non_parallel = Vector3::x();
    if dir.dot(&non_parallel).abs() > 0.95 {
        non_parallel = Vector3::y();
    }
    dir.cross(&non_parallel).normalized()
}

/// Return `dir` or `-dir` depending on which is more aligned with `target_dir`.
pub fn flip_for_alignment(dir: Vector3<f32>, target_dir: Vector3<f32>) -> Vector3<f32> {
    let d0 = target_dir.dot(&dir);
    let d1 = target_dir.dot(&(-dir));
    if d0 >= d1 {
        dir
    } else {
        -dir
    }
}

/// Return true if `dir` is more aligned with `target_dir` than `-dir`.
pub fn check_alignment(dir: Vector3<f32>, target_dir: Vector3<f32>) -> bool {
    target_dir.dot(&dir) >= target_dir.dot(&(-dir))
}

/// Rotate a vector around an axis by `phi` radians using Rodrigues' rotation formula.
pub fn rotate_around_axis(v: Vector3<f32>, phi: f32, axis: Vector3<f32>) -> Vector3<f32> {
    let axis = axis.normalized();
    if axis == Vector3::zeros() {
        return v;
    }
    let cos = phi.cos();
    let sin = phi.sin();
    v * cos + axis.cross(&v) * sin + axis * (axis.dot(&v)) * (1.0 - cos)
}

/// Rotate a point around an axis that passes through `axis_origin`.
pub fn rotate_point_around_axis(
    point: Vector3<f32>,
    phi: f32,
    axis_dir: Vector3<f32>,
    axis_origin: Vector3<f32>,
) -> Vector3<f32> {
    axis_origin + rotate_around_axis(point - axis_origin, phi, axis_dir)
}

/// Cylindrical radius in the XY plane.
pub fn radius(pt: Vector3<f32>) -> f32 {
    (pt.x * pt.x + pt.y * pt.y).sqrt()
}

/// Cylindrical polar angle in the XY plane, measured from +X toward +Y.
pub fn phi(pt: Vector3<f32>) -> f32 {
    pt.y.atan2(pt.x)
}

/// Spherical elevation angle (theta) from the XY plane.
///
/// Matches C# `VecOperations.fGetTheta`: `atan2(z, radius_xy)`.
pub fn theta(pt: Vector3<f32>) -> f32 {
    let r = radius(pt);
    pt.z.atan2(r)
}

/// Construct a point from cylindrical coordinates (radius, phi, z).
pub fn cyl_point(radius: f32, phi: f32, z: f32) -> Vector3<f32> {
    Vector3::new(radius * phi.cos(), radius * phi.sin(), z)
}

/// Construct a point from spherical coordinates (radius, phi, theta).
///
/// Matches C# `VecOperations.vecGetSphPoint`.
pub fn sph_point(radius: f32, phi: f32, theta: f32) -> Vector3<f32> {
    Vector3::new(
        radius * phi.cos() * theta.cos(),
        radius * phi.sin() * theta.cos(),
        radius * theta.sin(),
    )
}

/// Return a point with the same cylindrical (z, phi) but a new radius.
pub fn set_radius(pt: Vector3<f32>, new_radius: f32) -> Vector3<f32> {
    cyl_point(new_radius, phi(pt), pt.z)
}

/// Return a point with the same cylindrical (z, radius) but a new phi.
pub fn set_phi(pt: Vector3<f32>, new_phi: f32) -> Vector3<f32> {
    cyl_point(radius(pt), new_phi, pt.z)
}

/// Return a point with the same cylindrical (radius, phi) but a new z.
pub fn set_z(pt: Vector3<f32>, new_z: f32) -> Vector3<f32> {
    cyl_point(radius(pt), phi(pt), new_z)
}

/// Return a point shifted radially by `delta_radius`.
pub fn update_radius(pt: Vector3<f32>, delta_radius: f32) -> Vector3<f32> {
    set_radius(pt, radius(pt) + delta_radius)
}

/// Return a point rotated around the Z axis by `delta_phi` (radians).
pub fn update_phi(pt: Vector3<f32>, delta_phi: f32) -> Vector3<f32> {
    set_phi(pt, phi(pt) + delta_phi)
}

/// Return a point shifted along Z by `delta_z`.
pub fn update_z(pt: Vector3<f32>, delta_z: f32) -> Vector3<f32> {
    set_z(pt, pt.z + delta_z)
}

/// Normalized planar (XY) direction from the Z axis toward the point.
pub fn planar_dir(pt: Vector3<f32>) -> Vector3<f32> {
    Vector3::new(pt.x, pt.y, 0.0).normalized()
}

/// Angle between two vectors in radians.
pub fn angle_between(a: Vector3<f32>, b: Vector3<f32>) -> f32 {
    let na = a.norm();
    let nb = b.norm();
    if na <= f32::EPSILON || nb <= f32::EPSILON {
        return 0.0;
    }
    let cos = (a.dot(&b) / (na * nb)).clamp(-1.0, 1.0);
    cos.acos()
}

/// Signed angle between two vectors around a reference normal.
///
/// Ported from C# `VecOperations.fGetSignedAngleBetween`.
pub fn signed_angle_between(a: Vector3<f32>, b: Vector3<f32>, ref_normal: Vector3<f32>) -> f32 {
    const ERROR: f32 = 1e-20;
    if a.norm_squared() < ERROR || b.norm_squared() < ERROR || ref_normal.norm_squared() < ERROR {
        panic!("Vector3 with zero length.");
    }

    let a = a.normalized();
    let b = b.normalized();
    let ref_normal = ref_normal.normalized();

    let normal = flip_for_alignment(a.cross(&b), ref_normal);
    let theta = angle_between(a, b).abs();

    // Determine sign by checking which rotation maps `b` closer to `a` (same as C#).
    let pos_dot = a.dot(&rotate_around_axis(b, theta, normal));
    let neg_dot = a.dot(&rotate_around_axis(b, -theta, normal));

    if neg_dot > pos_dot {
        -theta
    } else {
        theta
    }
}

/// Rotate a point around the absolute Z axis.
pub fn rotate_around_z(point: Vector3<f32>, phi: f32) -> Vector3<f32> {
    rotate_point_around_axis(point, phi, Vector3::z(), Vector3::zeros())
}

/// Rotate a point around the absolute Z axis with a custom axis origin.
pub fn rotate_around_z_with_origin(
    point: Vector3<f32>,
    phi_rad: f32,
    axis_origin: Vector3<f32>,
) -> Vector3<f32> {
    let diff = point - axis_origin;
    axis_origin + set_phi(diff, phi(diff) + phi_rad)
}

/// Rotate and translate a point expressed in *frame-local* coordinates onto the given frame.
///
/// Ported from C# `VecOperations.vecTranslatePointOntoFrame`.
pub fn translate_point_onto_frame(frame: &LocalFrame, pt_local: Vector3<f32>) -> Vector3<f32> {
    frame.position()
        + pt_local.x * frame.local_x()
        + pt_local.y * frame.local_y()
        + pt_local.z * frame.local_z()
}

/// Rotate a direction expressed in *frame-local* coordinates onto the given frame.
pub fn translate_direction_onto_frame(frame: &LocalFrame, dir_local: Vector3<f32>) -> Vector3<f32> {
    dir_local.x * frame.local_x() + dir_local.y * frame.local_y() + dir_local.z * frame.local_z()
}

/// Express an absolute point in the coordinates of the given local frame.
///
/// Ported from C# `VecOperations.vecExpressPointInFrame`.
pub fn express_point_in_frame(frame: &LocalFrame, pt_world: Vector3<f32>) -> Vector3<f32> {
    let rel = pt_world - frame.position();
    Vector3::new(
        rel.dot(&frame.local_x()),
        rel.dot(&frame.local_y()),
        rel.dot(&frame.local_z()),
    )
}

/// Direction from the frame's local Z axis to the given point (in world space).
///
/// Ported from C# `VecOperations.vecGetDirectionToAxis`.
pub fn direction_to_axis(frame: &LocalFrame, pt_world: Vector3<f32>) -> Vector3<f32> {
    let rel = pt_world - frame.position();
    let fx = rel.dot(&frame.local_x());
    let fy = rel.dot(&frame.local_y());
    (fx * frame.local_x() + fy * frame.local_y()).normalized()
}

/// Radius (distance) from the frame's local Z axis to the given point.
///
/// Ported from C# `VecOperations.fGetRadiusToAxis`.
pub fn radius_to_axis(frame: &LocalFrame, pt_world: Vector3<f32>) -> f32 {
    let rel = pt_world - frame.position();
    let fx = rel.dot(&frame.local_x());
    let fy = rel.dot(&frame.local_y());
    (fx * fx + fy * fy).sqrt()
}

/// Polar angle (phi) around the frame's local Z axis to the given point.
///
/// Ported from C# `VecOperations.fGetPhiToAxis`.
pub fn phi_to_axis(frame: &LocalFrame, pt_world: Vector3<f32>) -> f32 {
    let rel = pt_world - frame.position();
    let fx = rel.dot(&frame.local_x());
    let fy = rel.dot(&frame.local_y());
    fy.atan2(fx)
}

/// Linear interpolation between two points.
pub fn linear_interpolation(pt1: Vector3<f32>, pt2: Vector3<f32>, ratio: f32) -> Vector3<f32> {
    pt1 + ratio * (pt2 - pt1)
}

/// Cylindrical interpolation between two points around the absolute Z axis.
///
/// Ported from C# `VecOperations.vecCylindricalInterpolation`. Note that the C# implementation
/// effectively assumes `axis_origin.xy == (0,0)` in its internal rotation sense check.
pub fn cylindrical_interpolation(
    pt1: Vector3<f32>,
    pt2: Vector3<f32>,
    ratio: f32,
    axis_origin: Vector3<f32>,
) -> Vector3<f32> {
    let axis_origin = set_z(axis_origin, 0.0);
    let min_angle = angle_between(pt1, pt2);

    let side1 = (pt1 - axis_origin).normalized();
    let side2 = (pt2 - axis_origin).normalized();
    let _normal = side1.cross(&side2);

    // Figure out rotation sense (matches C# logic).
    let dist_pos = (pt2 - rotate_around_z(pt1, min_angle)).norm();
    let dist_neg = (pt2 - rotate_around_z(pt1, -min_angle)).norm();
    let sense = if dist_neg < dist_pos { -1.0 } else { 1.0 };

    let r1 = radius(pt1 - axis_origin);
    let r2 = radius(pt2 - axis_origin);
    let inter_r = r1 + ratio * (r2 - r1);
    let inter_z = pt1.z + ratio * (pt2.z - pt1.z);

    let mut inter = rotate_around_z(inter_r * side1, sense * ratio * min_angle);
    inter = set_z(inter, inter_z);
    inter + axis_origin
}

/// Spherical interpolation between two points around the great circle defined by both points.
///
/// Ported from C# `VecOperations.vecSphericalInterpolation`. Note that the C# implementation
/// effectively assumes `axis_origin == Vector3::zeros()` in its internal rotation sense check.
pub fn spherical_interpolation(
    pt1: Vector3<f32>,
    pt2: Vector3<f32>,
    ratio: f32,
    axis_origin: Vector3<f32>,
) -> Vector3<f32> {
    let min_angle = angle_between(pt1, pt2);

    let side1 = (pt1 - axis_origin).normalized();
    let side2 = (pt2 - axis_origin).normalized();
    let normal = side1.cross(&side2);

    // Figure out rotation sense (matches C# logic).
    let dist_pos = (pt2 - rotate_around_axis(pt1, min_angle, normal)).norm();
    let dist_neg = (pt2 - rotate_around_axis(pt1, -min_angle, normal)).norm();
    let sense = if dist_neg < dist_pos { -1.0 } else { 1.0 };

    let r1 = (pt1 - axis_origin).norm();
    let r2 = (pt2 - axis_origin).norm();
    let inter_r = r1 + ratio * (r2 - r1);

    rotate_around_axis(inter_r * side1, sense * ratio * min_angle, normal) + axis_origin
}
