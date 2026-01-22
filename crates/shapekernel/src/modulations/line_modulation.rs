use std::ops::{Add, Mul, Sub};
use std::sync::Arc;

use nalgebra::Vector3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineModulationCoord {
    X,
    Y,
    Z,
}

/// 1D modulation queried by a ratio (typically in [0, 1]).
#[derive(Clone)]
pub struct LineModulation {
    func: Arc<dyn Fn(f32) -> f32 + Send + Sync>,
}

impl LineModulation {
    /// Constant line modulation.
    pub fn new_const(value: f32) -> Self {
        Self {
            func: Arc::new(move |_| value),
        }
    }

    /// Function-based line modulation.
    pub fn new_func<F>(func: F) -> Self
    where
        F: Fn(f32) -> f32 + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(func),
        }
    }

    /// Line modulation based on a discrete distribution.
    ///
    /// Ported from C# ShapeKernel `LineModulation(List<Vector3>, ECoord values, ECoord axis)`.
    /// The `axis` coordinate is interpreted as X (the independent variable) and should be in [0, 1].
    pub fn from_discrete_points(
        points: Vec<Vector3<f32>>,
        values: LineModulationCoord,
        axis: LineModulationCoord,
    ) -> Self {
        if points.is_empty() {
            return Self::new_const(0.0);
        }

        let mut x_values = Vec::new();
        let mut y_values = Vec::new();

        let first_x = get_coordinate(points[0], axis);
        let first_y = get_coordinate(points[0], values);
        x_values.push(first_x);
        y_values.push(first_y);

        for p in points.iter().skip(1) {
            let x = get_coordinate(*p, axis);
            let y = get_coordinate(*p, values);
            if x > *x_values.last().unwrap_or(&x) {
                x_values.push(x);
                y_values.push(y);
            }
        }

        // Fix start and end.
        if x_values[0] > 0.0 {
            let y0 = y_values[0];
            x_values.insert(0, 0.0);
            y_values.insert(0, y0);
        }
        if *x_values.last().unwrap() < 1.0 {
            let y_last = *y_values.last().unwrap();
            x_values.push(1.0);
            y_values.push(y_last);
        }

        Self::new_func(move |mut x| {
            x = x.clamp(0.0, 1.0);

            for i in 1..x_values.len() {
                let lower = i - 1;
                let upper = i;
                let x0 = x_values[lower];
                let x1 = x_values[upper];

                if x >= x0 && x <= x1 {
                    let denom = (x1 - x0).max(f32::EPSILON);
                    let lr = (x - x0) / denom;
                    let y0 = y_values[lower];
                    let y1 = y_values[upper];
                    return y0 + lr * (y1 - y0);
                }
            }

            *y_values.last().unwrap_or(&0.0)
        })
    }

    /// C#-style alias for `get`.
    pub fn f_get_modulation(&self, ratio: f32) -> f32 {
        self.get(ratio)
    }

    pub fn get(&self, ratio: f32) -> f32 {
        (self.func)(ratio)
    }
}

#[derive(Clone)]
pub struct Distribution {
    pub total_length: f32,
    pub modulation: LineModulation,
}

impl Distribution {
    pub fn new(total_length: f32, modulation: LineModulation) -> Self {
        Self {
            total_length,
            modulation,
        }
    }
}

/// Special case of a distribution used to describe contours for rotationally symmetric objects.
pub type GenericContour = Distribution;

fn get_coordinate(pt: Vector3<f32>, coord: LineModulationCoord) -> f32 {
    match coord {
        LineModulationCoord::X => pt.x,
        LineModulationCoord::Y => pt.y,
        LineModulationCoord::Z => pt.z,
    }
}

impl Add for LineModulation {
    type Output = LineModulation;

    fn add(self, rhs: LineModulation) -> Self::Output {
        let a = self.func.clone();
        let b = rhs.func.clone();
        LineModulation::new_func(move |r| a(r) + b(r))
    }
}

impl Sub for LineModulation {
    type Output = LineModulation;

    fn sub(self, rhs: LineModulation) -> Self::Output {
        let a = self.func.clone();
        let b = rhs.func.clone();
        LineModulation::new_func(move |r| a(r) - b(r))
    }
}

impl Mul<f32> for LineModulation {
    type Output = LineModulation;

    fn mul(self, rhs: f32) -> Self::Output {
        let a = self.func.clone();
        LineModulation::new_func(move |r| rhs * a(r))
    }
}
