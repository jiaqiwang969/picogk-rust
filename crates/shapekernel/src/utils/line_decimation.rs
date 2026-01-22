use nalgebra::Vector3;

/// Resample a polyline by decimating points that lie on a straight line given an error threshold.
///
/// Ported from C# `LineDecimation`.
#[derive(Debug, Clone)]
pub struct LineDecimation {
    points: Vec<Vector3<f32>>,
    decimated: Vec<Vector3<f32>>,
}

impl LineDecimation {
    pub fn new(points: Vec<Vector3<f32>>, max_error_mm: f32) -> Self {
        let mut indices = Vec::new();
        if !points.is_empty() {
            let mut start = 0usize;
            indices.push(start);
            while start < points.len().saturating_sub(1) {
                let end = next_index(&points, start, max_error_mm);
                start = end;
                indices.push(start);
            }
        }

        let decimated = indices.into_iter().map(|i| points[i]).collect();
        Self { points, decimated }
    }

    pub fn decimated_points(&self) -> &[Vector3<f32>] {
        &self.decimated
    }

    pub fn into_decimated_points(self) -> Vec<Vector3<f32>> {
        self.decimated
    }

    pub fn original_points(&self) -> &[Vector3<f32>] {
        &self.points
    }
}

fn next_index(points: &[Vector3<f32>], start: usize, max_error_mm: f32) -> usize {
    if start >= points.len().saturating_sub(2) {
        return points.len().saturating_sub(1);
    }

    let mut end = start + 1;
    for idx in (start + 2)..points.len() {
        let error = max_error(&points[start..=idx]);
        if error > max_error_mm {
            break;
        }
        end = idx;
    }
    end
}

fn max_error(line_points: &[Vector3<f32>]) -> f32 {
    if line_points.len() < 3 {
        return 0.0;
    }

    let a = line_points[0];
    let b = *line_points.last().unwrap();
    let dir = b - a;
    let dir_len = dir.norm();
    if dir_len <= f32::EPSILON {
        return 0.0;
    }

    let mut max = 0.0f32;
    for p in &line_points[1..line_points.len() - 1] {
        let v = *p - a;
        // Perpendicular distance of v to the line direction.
        let dist = v.cross(&dir).norm() / dir_len;
        max = max.max(dist);
    }
    max
}
