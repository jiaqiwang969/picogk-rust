use crate::modulations::LineModulation;
use std::ops::{Add, Mul, Sub};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceModulationLine {
    First,
    Second,
}

/// 2D modulation queried by (phi, length_ratio).
///
/// The second coordinate is called `length_ratio` to mirror the original C# API,
/// but it can represent any second parameter (e.g. theta on a sphere).
#[derive(Clone)]
pub struct SurfaceModulation {
    func: Arc<dyn Fn(f32, f32) -> f32 + Send + Sync>,
}

impl SurfaceModulation {
    /// Constant surface modulation.
    pub fn new_const(value: f32) -> Self {
        Self {
            func: Arc::new(move |_, _| value),
        }
    }

    /// Function-based surface modulation.
    pub fn new_func<F>(func: F) -> Self
    where
        F: Fn(f32, f32) -> f32 + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(func),
        }
    }

    /// Surface modulation derived from a line modulation.
    pub fn from_line(line: LineModulation, which: SurfaceModulationLine) -> Self {
        let f = line.clone();
        match which {
            SurfaceModulationLine::First => Self::new_func(move |phi, _| f.get(phi)),
            SurfaceModulationLine::Second => Self::new_func(move |_, lr| f.get(lr)),
        }
    }

    /// Surface modulation derived from a PicoGK image.
    ///
    /// The input coordinates are interpreted as ratios in [0, 1] (matching the C# ShapeKernel).
    /// The mapping function converts image gray values into physical modulation values.
    pub fn from_image<I, M>(image: I, mapping: M) -> Self
    where
        I: picogk::Image + Send + Sync + 'static,
        M: Fn(f32) -> f32 + Send + Sync + 'static,
    {
        let image = std::sync::Arc::new(image);
        let mapping = std::sync::Arc::new(mapping);

        Self::new_func(move |phi_ratio, length_ratio| {
            let phi_ratio = phi_ratio.clamp(0.0, 1.0);
            let length_ratio = length_ratio.clamp(0.0, 1.0);

            let x_range = image.width().saturating_sub(1) as f32;
            let y_range = image.height().saturating_sub(1) as f32;
            if x_range <= 0.0 || y_range <= 0.0 {
                return 0.0;
            }

            // Mirror the X axis to match the original C# implementation.
            let x = (x_range - phi_ratio * x_range).round() as i32;
            let y = (length_ratio * y_range).round() as i32;

            let x = x.clamp(0, x_range as i32) as usize;
            let y = y.clamp(0, y_range as i32) as usize;

            let gray = image.gray_value(x, y);
            mapping(gray)
        })
    }

    /// C#-style alias for `get`.
    pub fn f_get_modulation(&self, phi: f32, length_ratio: f32) -> f32 {
        self.get(phi, length_ratio)
    }

    pub fn get(&self, phi: f32, length_ratio: f32) -> f32 {
        (self.func)(phi, length_ratio)
    }
}

impl Add for SurfaceModulation {
    type Output = SurfaceModulation;

    fn add(self, rhs: SurfaceModulation) -> Self::Output {
        let a = self.func.clone();
        let b = rhs.func.clone();
        SurfaceModulation::new_func(move |p, l| a(p, l) + b(p, l))
    }
}

impl Sub for SurfaceModulation {
    type Output = SurfaceModulation;

    fn sub(self, rhs: SurfaceModulation) -> Self::Output {
        let a = self.func.clone();
        let b = rhs.func.clone();
        SurfaceModulation::new_func(move |p, l| a(p, l) - b(p, l))
    }
}

impl Mul<f32> for SurfaceModulation {
    type Output = SurfaceModulation;

    fn mul(self, rhs: f32) -> Self::Output {
        let a = self.func.clone();
        SurfaceModulation::new_func(move |p, l| rhs * a(p, l))
    }
}
