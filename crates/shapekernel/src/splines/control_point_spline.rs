use crate::splines::Spline;
use nalgebra::Vector3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplineEnds {
    Open,
    Closed,
}

/// B-spline based control point spline (ported from C# ShapeKernel).
#[derive(Debug, Clone)]
pub struct ControlPointSpline {
    ends: SplineEnds,
    knot: Vec<f32>,
    control_points: Vec<Vector3<f32>>,
    degree: usize,
    error: f32,
}

impl ControlPointSpline {
    pub fn new(control_points: Vec<Vector3<f32>>) -> Self {
        Self::new_with_options(control_points, 2, SplineEnds::Open)
    }

    pub fn new_with_options(
        mut control_points: Vec<Vector3<f32>>,
        degree: usize,
        ends: SplineEnds,
    ) -> Self {
        let error = 1e-7f32;

        if ends == SplineEnds::Closed {
            // If first and last are identical, drop the last.
            if control_points.len() >= 2
                && (control_points[0] - control_points[control_points.len() - 1]).norm() < error
            {
                control_points.pop();
            }
        }

        let mut spline = Self {
            ends,
            knot: Vec::new(),
            control_points,
            degree,
            error,
        };
        spline.knot = spline.build_knot_vector();
        spline
    }

    pub fn control_points(&self) -> &[Vector3<f32>] {
        &self.control_points
    }

    pub fn degree(&self) -> usize {
        self.degree
    }

    fn build_knot_vector(&mut self) -> Vec<f32> {
        match self.ends {
            SplineEnds::Open => {
                let n_ctrl = self.control_points.len() as u32;
                let n_knots = n_ctrl + self.degree as u32 + 1;

                let n_valid_range = n_knots - self.degree as u32 - (self.degree as u32 + 1);
                let dr = 1.0 / n_valid_range as f32;

                let mut vec = vec![0.0f32; n_knots as usize];
                for (i, v) in vec.iter_mut().enumerate() {
                    let mut value = -(dr * self.degree as f32) + dr * i as f32;
                    value = value.clamp(0.0, 1.0);
                    *v = value;
                }
                vec
            }
            SplineEnds::Closed => {
                // Add n-1 control points (repeat the first control points).
                let n_before = self.control_points.len();
                if n_before >= 2 {
                    for i in 0..n_before - 1 {
                        let p = self.control_points[i];
                        self.control_points.push(p);
                    }
                }

                let n_ctrl = self.control_points.len() as u32;
                let n_knots = n_ctrl + self.degree as u32 + 1;

                let n_valid_range = n_knots - self.degree as u32 - (self.degree as u32 + 1);
                let dr = 1.0 / n_valid_range as f32;

                let mut vec = vec![0.0f32; n_knots as usize];
                for (i, v) in vec.iter_mut().enumerate() {
                    let value = -(dr * self.degree as f32) + dr * i as f32;
                    *v = value;
                }
                vec
            }
        }
    }

    fn base_func(&self, t: f32, ctrl: usize, degree: usize) -> f32 {
        if degree == 0 {
            let left = self.knot[ctrl];
            let right = self.knot[ctrl + 1];
            let last_knot = *self.knot.last().unwrap_or(&1.0);

            if (t >= left && t < right)
                || ((t - right).abs() < self.error && (t - last_knot).abs() < self.error)
            {
                1.0
            } else {
                0.0
            }
        } else {
            let mut value = 0.0f32;
            let k = &self.knot;

            let denom1 = k[ctrl + degree] - k[ctrl];
            if denom1.abs() > self.error {
                value += (t - k[ctrl]) / denom1 * self.base_func(t, ctrl, degree - 1);
            }

            let denom2 = k[ctrl + degree + 1] - k[ctrl + 1];
            if denom2.abs() > self.error {
                value +=
                    (k[ctrl + degree + 1] - t) / denom2 * self.base_func(t, ctrl + 1, degree - 1);
            }

            value
        }
    }

    pub fn point_at(&self, length_ratio: f32) -> Vector3<f32> {
        let t = length_ratio;
        let mut pt = Vector3::zeros();
        for (i, cp) in self.control_points.iter().enumerate() {
            let b = self.base_func(t, i, self.degree);
            pt += b * *cp;
        }
        pt
    }
}

impl Spline for ControlPointSpline {
    fn point_at(&self, length_ratio: f32) -> Vector3<f32> {
        self.point_at(length_ratio)
    }
}
