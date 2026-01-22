use nalgebra::Vector3;

use crate::frames::LocalFrame;
use crate::splines::{ControlPointSpline, Spline, SplineEnds};
use crate::utils::vec_operations;

/// Return the polyline length of `points`.
pub fn total_length(points: &[Vector3<f32>]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    points.windows(2).map(|w| (w[1] - w[0]).norm()).sum::<f32>()
}

/// Return cumulative lengths along the polyline.
///
/// The first entry is always 0.0 and the last is the total length.
pub fn lengths_at_indices(points: &[Vector3<f32>]) -> Vec<f32> {
    let mut lengths = Vec::with_capacity(points.len().max(1));
    let mut total = 0.0f32;
    lengths.push(0.0);
    for w in points.windows(2) {
        total += (w[1] - w[0]).norm();
        lengths.push(total);
    }
    lengths
}

/// Linear interpolation between `start` and `end` with `samples` points.
pub fn linear_interpolation(
    start: Vector3<f32>,
    end: Vector3<f32>,
    samples: usize,
) -> Vec<Vector3<f32>> {
    let samples = samples.max(2);
    let mut out = Vec::with_capacity(samples);
    for i in 0..samples {
        let t = i as f32 / (samples - 1) as f32;
        out.push(start + t * (end - start));
    }
    out
}

/// Resample `points` so that segments are (approximately) equally spaced.
///
/// This matches the C# ShapeKernel convention where `target_segments` is the
/// number of segments, and the returned list has `target_segments + 1` points.
pub fn reparameterize_by_segments(
    points: &[Vector3<f32>],
    target_segments: usize,
) -> Vec<Vector3<f32>> {
    if points.len() < 2 {
        return points.to_vec();
    }

    let target_segments = target_segments.max(1);
    let lengths = lengths_at_indices(points);
    let total = *lengths.last().unwrap_or(&0.0);
    if total <= f32::EPSILON {
        return vec![points[0], *points.last().unwrap()];
    }

    let step = total / target_segments as f32;
    let mut out = Vec::with_capacity(target_segments + 1);
    out.push(points[0]);

    for j in 1..target_segments {
        let target_len = step * j as f32;

        // Find the first index where cum_len >= target_len.
        let mut upper = 1usize;
        while upper < lengths.len() && lengths[upper] < target_len {
            upper += 1;
        }
        if upper >= points.len() {
            break;
        }
        let lower = upper - 1;
        let lower_len = lengths[lower];
        let upper_len = lengths[upper];

        let denom = (upper_len - lower_len).max(f32::EPSILON);
        let t = (target_len - lower_len) / denom;

        let p = points[lower] + t * (points[upper] - points[lower]);
        out.push(p);
    }

    out.push(*points.last().unwrap());
    out
}

/// Resample `points` using a target spacing (in the same units as the points).
///
/// The C# implementation clamps to at least 10 segments.
pub fn reparameterize_by_spacing(
    points: &[Vector3<f32>],
    target_spacing: f32,
) -> Vec<Vector3<f32>> {
    if points.len() < 2 {
        return points.to_vec();
    }
    if target_spacing <= f32::EPSILON {
        return points.to_vec();
    }

    let len = total_length(points);
    let target_segments = (len / target_spacing).max(10.0) as usize;
    reparameterize_by_segments(points, target_segments)
}

/// Average spacing between points (total length divided by number of segments).
pub fn average_point_spacing(points: &[Vector3<f32>]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    total_length(points) / (points.len() - 1) as f32
}

/// Split a list at the given index (no overlap).
pub fn split_lists(
    points: &[Vector3<f32>],
    first_index_of_second_list: usize,
) -> (Vec<Vector3<f32>>, Vec<Vector3<f32>>) {
    let idx = first_index_of_second_list.min(points.len());
    (points[..idx].to_vec(), points[idx..].to_vec())
}

/// Combine multiple lists of points into one list.
pub fn combine_lists(lists: &[Vec<Vector3<f32>>]) -> Vec<Vector3<f32>> {
    let total: usize = lists.iter().map(|l| l.len()).sum();
    let mut out = Vec::with_capacity(total);
    for list in lists {
        out.extend_from_slice(list);
    }
    out
}

/// Rotate points around the absolute Z axis by `angle_rad`.
pub fn rotate_list_around_z(points: &[Vector3<f32>], angle_rad: f32) -> Vec<Vector3<f32>> {
    points
        .iter()
        .map(|&p| {
            vec_operations::rotate_point_around_axis(p, angle_rad, Vector3::z(), Vector3::zeros())
        })
        .collect()
}

/// Translate points by a given vector.
pub fn translate_list(points: &[Vector3<f32>], shift: Vector3<f32>) -> Vec<Vector3<f32>> {
    points.iter().map(|&p| p + shift).collect()
}

/// Scale points by a factor with respect to the absolute origin.
pub fn scale_list(points: &[Vector3<f32>], scale: f32) -> Vec<Vector3<f32>> {
    points.iter().map(|&p| p * scale).collect()
}

/// NURB-subdivision style smoothing (C# uses a degree-2 open B-spline).
pub fn nurb_spline(control_points: Vec<Vector3<f32>>, samples: usize) -> Vec<Vector3<f32>> {
    let spline = ControlPointSpline::new_with_options(control_points, 2, SplineEnds::Open);
    spline.points(samples)
}

/// Oversample a polyline by inserting `samples_per_step` points per original segment.
pub fn over_sample_list(points: &[Vector3<f32>], samples_per_step: usize) -> Vec<Vector3<f32>> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let sps = samples_per_step.max(1);
    let mut out = Vec::with_capacity((points.len() - 1) * sps + 1);
    for w in points.windows(2) {
        let a = w[0];
        let b = w[1];
        for j in 0..sps {
            let t = j as f32 / sps as f32;
            out.push(a + t * (b - a));
        }
    }
    out.push(*points.last().unwrap());
    out
}

/// Subsample a list by taking every `sample_size`-th point, always keeping the last.
pub fn sub_sample_list(points: &[Vector3<f32>], sample_size: usize) -> Vec<Vector3<f32>> {
    if points.is_empty() {
        return Vec::new();
    }
    let step = sample_size.max(1);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < points.len() {
        out.push(points[i]);
        i += step;
    }
    if *out.last().unwrap() != *points.last().unwrap() {
        out.push(*points.last().unwrap());
    }
    out
}

/// Rotate and translate a list of points (interpreted as frame-local coordinates) onto a frame.
pub fn translate_list_onto_frame(
    frame: &LocalFrame,
    points_local: &[Vector3<f32>],
) -> Vec<Vector3<f32>> {
    points_local
        .iter()
        .map(|&p| vec_operations::translate_point_onto_frame(frame, p))
        .collect()
}

/// Express a list of world points in the coordinate system of a frame.
pub fn express_list_in_frame(
    frame: &LocalFrame,
    points_world: &[Vector3<f32>],
) -> Vec<Vector3<f32>> {
    points_world
        .iter()
        .map(|&p| vec_operations::express_point_in_frame(frame, p))
        .collect()
}

/// Rotate points around an arbitrary 3D axis.
pub fn rotate_list_around_axis(
    points: &[Vector3<f32>],
    phi_rad: f32,
    axis_dir: Vector3<f32>,
    axis_origin: Vector3<f32>,
) -> Vec<Vector3<f32>> {
    points
        .iter()
        .map(|&p| vec_operations::rotate_point_around_axis(p, phi_rad, axis_dir, axis_origin))
        .collect()
}

/// Average of all points (centroid of the point set).
pub fn average(points: &[Vector3<f32>]) -> Vector3<f32> {
    if points.is_empty() {
        return Vector3::zeros();
    }
    let sum = points.iter().fold(Vector3::zeros(), |acc, &p| acc + p);
    sum / points.len() as f32
}

/// Closest point from the list to a given start position.
pub fn closest_point(points: &[Vector3<f32>], start: Vector3<f32>) -> Vector3<f32> {
    let mut min_dist = f32::MAX;
    let mut near = Vector3::zeros();
    for &p in points {
        let d = (p - start).norm_squared();
        if d < min_dist {
            min_dist = d;
            near = p;
        }
    }
    near
}

/// Distance to the closest point in the list.
pub fn distance_to_closest_point(points: &[Vector3<f32>], start: Vector3<f32>) -> f32 {
    let mut min_dist = f32::MAX;
    for &p in points {
        let d = (p - start).norm_squared();
        if d < min_dist {
            min_dist = d;
        }
    }
    min_dist.sqrt()
}

/// Cluster points by skipping any point within `clustering_range` of an already accepted point.
pub fn clustered_points(points: &[Vector3<f32>], clustering_range: f32) -> Vec<Vector3<f32>> {
    if points.is_empty() {
        return Vec::new();
    }

    let dist2 = clustering_range * clustering_range;
    let mut clustered = vec![points[0]];

    for &p in points.iter().skip(1) {
        let near = closest_point(&clustered, p);
        if (near - p).norm_squared() > dist2 {
            clustered.push(p);
        }
    }
    clustered
}

/// Snap each point to the closest surface point on the target voxel field.
pub fn snapped_spline(points: &[Vector3<f32>], target: &picogk::Voxels) -> Vec<Vector3<f32>> {
    points
        .iter()
        .map(|&p| target.closest_point_on_surface(p).unwrap_or(p))
        .collect()
}
