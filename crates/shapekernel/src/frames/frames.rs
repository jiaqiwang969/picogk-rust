use crate::frames::LocalFrame;
use crate::splines::Spline;
use crate::utils::{spline_operations, vec_operations};
use nalgebra::Vector3;
use picogk::Vector3Ext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramesType {
    Cylindrical,
    Spherical,
    Z,
    MinRotation,
}

/// A sequence of local coordinate frames along a spine.
///
/// This is a close port of the C# `Frames` class; sampling assumes the internal
/// point list is approximately equally spaced (reparameterized at construction).
#[derive(Debug, Clone)]
pub struct Frames {
    points: Vec<Vector3<f32>>,
    local_x: Vec<Vector3<f32>>,
    local_y: Vec<Vector3<f32>>,
    local_z: Vec<Vector3<f32>>,
}

impl Frames {
    /// Extrude a constant local frame along a straight line of `length_mm`.
    pub fn new(length_mm: f32, const_frame: LocalFrame, reparam_spacing: f32) -> Self {
        let start = const_frame.position();
        let dir = const_frame.local_z();
        let end = start + length_mm * dir;
        let base = vec![start, end];
        Self::from_points_const_frame(&base, const_frame, reparam_spacing)
    }

    /// Extrude a constant local frame along a polyline.
    pub fn from_points_const_frame(
        points: &[Vector3<f32>],
        const_frame: LocalFrame,
        reparam_spacing: f32,
    ) -> Self {
        let points = spline_operations::reparameterize_by_spacing(points, reparam_spacing);
        let n = points.len().max(1);
        Self {
            points: points.clone(),
            local_x: vec![const_frame.local_x(); n],
            local_y: vec![const_frame.local_y(); n],
            local_z: vec![const_frame.local_z(); n],
        }
    }

    /// Align frames along a polyline using tangents for local Z and a constant target direction for local X.
    pub fn from_points_target_x(
        points: &[Vector3<f32>],
        target_x: Vector3<f32>,
        reparam_spacing: f32,
    ) -> Self {
        let target_x = target_x.normalized();
        let points = spline_operations::reparameterize_by_spacing(points, reparam_spacing);
        let local_z = tangent_directions(&points);

        let mut local_x = Vec::with_capacity(points.len());
        for &z in &local_z {
            local_x.push(align_with_target_x(z, target_x));
        }

        let local_y = local_x
            .iter()
            .zip(local_z.iter())
            .map(|(&x, &z)| LocalFrame::local_y_from(z, x))
            .collect::<Vec<_>>();

        Self {
            points,
            local_x,
            local_y,
            local_z,
        }
    }

    /// Align frames along a polyline using tangents for local Z and a derived target direction for local X.
    pub fn from_points_type(
        points: &[Vector3<f32>],
        frame_type: FramesType,
        reparam_spacing: f32,
    ) -> Self {
        let points = spline_operations::reparameterize_by_spacing(points, reparam_spacing);
        let local_z = tangent_directions(&points);

        let mut local_x = Vec::with_capacity(points.len());

        let mut last_local_x: Option<Vector3<f32>> = None;
        for (i, &pt) in points.iter().enumerate() {
            let z = local_z[i];

            let x = match frame_type {
                FramesType::MinRotation => {
                    // First frame: seed with Z-type target, then keep re-aligning to last local X.
                    let target = last_local_x.unwrap_or_else(|| target_x_for(pt, FramesType::Z));
                    let x = align_with_target_x(z, target);
                    last_local_x = Some(x);
                    x
                }
                _ => align_with_target_x(z, target_x_for(pt, frame_type)),
            };

            local_x.push(x);
        }

        let local_y = local_x
            .iter()
            .zip(local_z.iter())
            .map(|(&x, &z)| LocalFrame::local_y_from(z, x))
            .collect::<Vec<_>>();

        Self {
            points,
            local_x,
            local_y,
            local_z,
        }
    }

    pub fn points(&self) -> &[Vector3<f32>] {
        &self.points
    }

    pub fn vec_get_spine_along_length(&self, length_ratio: f32) -> Vector3<f32> {
        sample_along(&self.points, length_ratio)
    }

    pub fn vec_get_local_x_along_length(&self, length_ratio: f32) -> Vector3<f32> {
        sample_along(&self.local_x, length_ratio)
    }

    pub fn vec_get_local_y_along_length(&self, length_ratio: f32) -> Vector3<f32> {
        sample_along(&self.local_y, length_ratio)
    }

    pub fn vec_get_local_z_along_length(&self, length_ratio: f32) -> Vector3<f32> {
        sample_along(&self.local_z, length_ratio)
    }

    pub fn local_frame(&self, length_ratio: f32) -> LocalFrame {
        let pos = self.vec_get_spine_along_length(length_ratio);
        let x = self.vec_get_local_x_along_length(length_ratio);
        let z = self.vec_get_local_z_along_length(length_ratio);
        LocalFrame::with_zx(pos, z, x)
    }
}

impl Spline for Frames {
    fn point_at(&self, length_ratio: f32) -> Vector3<f32> {
        self.vec_get_spine_along_length(length_ratio)
    }
}

fn sample_along(list: &[Vector3<f32>], length_ratio: f32) -> Vector3<f32> {
    if list.is_empty() {
        return Vector3::zeros();
    }
    if list.len() == 1 {
        return list[0];
    }

    let t = length_ratio.clamp(0.0, 1.0) * (list.len() - 1) as f32;
    let lower = (t.floor() as usize).min(list.len() - 1);
    let upper = (lower + 1).min(list.len() - 1);
    let s = t - lower as f32;
    list[lower] + s * (list[upper] - list[lower])
}

fn tangent_directions(points: &[Vector3<f32>]) -> Vec<Vector3<f32>> {
    if points.len() < 2 {
        return vec![Vector3::z()];
    }

    let mut tangents = Vec::with_capacity(points.len());
    for i in 1..points.len() - 1 {
        tangents.push((points[i] - points[i - 1]).normalized());
    }

    if tangents.is_empty() {
        let t = (points[1] - points[0]).normalized();
        return vec![t, t];
    }

    // Ensure continuous start and end.
    tangents.insert(0, tangents[0]);
    tangents.push(*tangents.last().unwrap());
    tangents
}

fn align_with_target_x(local_z: Vector3<f32>, target_x: Vector3<f32>) -> Vector3<f32> {
    let local_z = local_z.normalized();
    let target_x = target_x.normalized();

    // Project target_x onto the plane orthogonal to local_z.
    let mut x = target_x - local_z * local_z.dot(&target_x);
    x = x.normalized();
    if x == Vector3::zeros() {
        x = vec_operations::orthogonal_dir(local_z);
    }

    vec_operations::flip_for_alignment(x, target_x).normalized()
}

fn target_x_for(pt: Vector3<f32>, frame_type: FramesType) -> Vector3<f32> {
    match frame_type {
        FramesType::Cylindrical => Vector3::new(pt.x, pt.y, 0.0).normalized(),
        FramesType::Spherical => pt.normalized(),
        FramesType::Z | FramesType::MinRotation => Vector3::z(),
    }
}
