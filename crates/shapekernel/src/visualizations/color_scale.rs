use crate::splines::{ControlPointSpline, Spline, SplineEnds};
use crate::uf;
use crate::utils::spline_operations;
use crate::visualizations::spectrum::ISpectrum;
use nalgebra::Vector3;
use picogk::ColorFloat;

/// Color scale interface (ported from C# `IColorScale`).
pub trait ColorScale {
    fn clr_get_color(&self, value: f32) -> ColorFloat;
    fn f_get_min_value(&self) -> f32;
    fn f_get_max_value(&self) -> f32;

    // More idiomatic aliases.
    fn color(&self, value: f32) -> ColorFloat {
        self.clr_get_color(value)
    }
    fn min_value(&self) -> f32 {
        self.f_get_min_value()
    }
    fn max_value(&self) -> f32 {
        self.f_get_max_value()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LinearColorScale2D {
    min_value: f32,
    max_value: f32,
    clr_min: ColorFloat,
    clr_max: ColorFloat,
}

impl LinearColorScale2D {
    /// 2D color scale that interpolates linearly between min and max color on RGB basis.
    pub fn new(clr_min: ColorFloat, clr_max: ColorFloat, min_value: f32, max_value: f32) -> Self {
        Self {
            min_value,
            max_value,
            clr_min,
            clr_max,
        }
    }

    fn interpolated(&self, v1: f32, v2: f32, value: f32) -> f32 {
        let denom = (self.max_value - self.min_value).max(f32::EPSILON);
        let ratio = (value - self.min_value) / denom;
        v1 + ratio * (v2 - v1)
    }
}

impl ColorScale for LinearColorScale2D {
    fn clr_get_color(&self, value: f32) -> ColorFloat {
        let value = value.clamp(self.min_value, self.max_value);
        let r = self
            .interpolated(self.clr_min.r, self.clr_max.r, value)
            .clamp(0.0, 1.0);
        let g = self
            .interpolated(self.clr_min.g, self.clr_max.g, value)
            .clamp(0.0, 1.0);
        let b = self
            .interpolated(self.clr_min.b, self.clr_max.b, value)
            .clamp(0.0, 1.0);
        ColorFloat::new(r, g, b, 1.0)
    }

    fn f_get_min_value(&self) -> f32 {
        self.min_value
    }

    fn f_get_max_value(&self) -> f32 {
        self.max_value
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SmoothColorScale2D {
    inner: LinearColorScale2D,
}

impl SmoothColorScale2D {
    /// 2D color scale that interpolates smoothly between min and max color on RGB basis.
    /// Uses `uf::trans_fixed` internally (ported from C# `Uf.fTransFixed`).
    pub fn new(clr_min: ColorFloat, clr_max: ColorFloat, min_value: f32, max_value: f32) -> Self {
        Self {
            inner: LinearColorScale2D::new(clr_min, clr_max, min_value, max_value),
        }
    }

    fn interpolated(&self, v1: f32, v2: f32, value: f32) -> f32 {
        let denom = (self.inner.max_value - self.inner.min_value).max(f32::EPSILON);
        let ratio = ((value - self.inner.min_value) / denom).clamp(0.0, 1.0);
        uf::trans_fixed(v1, v2, ratio)
    }
}

impl ColorScale for SmoothColorScale2D {
    fn clr_get_color(&self, value: f32) -> ColorFloat {
        let value = value.clamp(self.inner.min_value, self.inner.max_value);
        let r = self
            .interpolated(self.inner.clr_min.r, self.inner.clr_max.r, value)
            .clamp(0.0, 1.0);
        let g = self
            .interpolated(self.inner.clr_min.g, self.inner.clr_max.g, value)
            .clamp(0.0, 1.0);
        let b = self
            .interpolated(self.inner.clr_min.b, self.inner.clr_max.b, value)
            .clamp(0.0, 1.0);
        ColorFloat::new(r, g, b, 1.0)
    }

    fn f_get_min_value(&self) -> f32 {
        self.inner.min_value
    }

    fn f_get_max_value(&self) -> f32 {
        self.inner.max_value
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CustomColorScale2D {
    inner: LinearColorScale2D,
    transition: f32,
    smoothness: f32,
}

impl CustomColorScale2D {
    /// 2D color scale with a customizable smooth transition.
    /// Uses `uf::trans_smooth` internally (ported from C# `Uf.fTransSmooth`).
    pub fn new(
        clr_min: ColorFloat,
        clr_max: ColorFloat,
        min_value: f32,
        max_value: f32,
        transition: f32,
        smoothness: f32,
    ) -> Self {
        Self {
            inner: LinearColorScale2D::new(clr_min, clr_max, min_value, max_value),
            transition,
            smoothness,
        }
    }

    fn interpolated(&self, v1: f32, v2: f32, value: f32) -> f32 {
        uf::trans_smooth(v1, v2, value, self.transition, self.smoothness)
    }
}

impl ColorScale for CustomColorScale2D {
    fn clr_get_color(&self, value: f32) -> ColorFloat {
        let value = value.clamp(self.inner.min_value, self.inner.max_value);
        let r = self
            .interpolated(self.inner.clr_min.r, self.inner.clr_max.r, value)
            .clamp(0.0, 1.0);
        let g = self
            .interpolated(self.inner.clr_min.g, self.inner.clr_max.g, value)
            .clamp(0.0, 1.0);
        let b = self
            .interpolated(self.inner.clr_min.b, self.inner.clr_max.b, value)
            .clamp(0.0, 1.0);
        ColorFloat::new(r, g, b, 1.0)
    }

    fn f_get_min_value(&self) -> f32 {
        self.inner.min_value
    }

    fn f_get_max_value(&self) -> f32 {
        self.inner.max_value
    }
}

#[derive(Debug, Clone)]
pub struct ColorScale3D {
    smooth_rgb_list: Vec<Vector3<f32>>,
    min_value: f32,
    max_value: f32,
}

impl ColorScale3D {
    /// 3D color scale that interpolates smoothly between the sequence of colors in the specified spectrum.
    pub fn new(spectrum: &dyn ISpectrum, min_value: f32, max_value: f32) -> Self {
        let raw = spectrum.a_get_raw_rgb_list();
        let spline = ControlPointSpline::new_with_options(raw, 2, SplineEnds::Open);
        let smooth = spline.points(500);
        let smooth = spline_operations::reparameterize_by_segments(&smooth, 500);
        Self {
            smooth_rgb_list: smooth,
            min_value,
            max_value,
        }
    }
}

impl ColorScale for ColorScale3D {
    fn clr_get_color(&self, value: f32) -> ColorFloat {
        let value = value.clamp(self.min_value, self.max_value);
        let denom = (self.max_value - self.min_value).max(f32::EPSILON);
        let lr = (value - self.min_value) / denom;

        let idx = (lr * (self.smooth_rgb_list.len().saturating_sub(1)) as f32) as usize;
        let idx = idx.min(self.smooth_rgb_list.len().saturating_sub(1));

        let rgb = self.smooth_rgb_list[idx];
        let r = (rgb.x as i32).clamp(0, 255) as f32 / 255.0;
        let g = (rgb.y as i32).clamp(0, 255) as f32 / 255.0;
        let b = (rgb.z as i32).clamp(0, 255) as f32 / 255.0;
        ColorFloat::new(r, g, b, 1.0)
    }

    fn f_get_min_value(&self) -> f32 {
        self.min_value
    }

    fn f_get_max_value(&self) -> f32 {
        self.max_value
    }
}
