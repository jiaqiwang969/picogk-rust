use crate::frames::LocalFrame;
use crate::splines::{ControlPointSpline, Spline};
use nalgebra::Vector3;
use picogk::Vector3Ext;

/// Spline defined by start/end points and tangent directions (ported from C# ShapeKernel).
#[derive(Debug, Clone)]
pub struct TangentialControlSpline {
    bspline: ControlPointSpline,
}

impl TangentialControlSpline {
    pub fn new(
        start: Vector3<f32>,
        end: Vector3<f32>,
        start_dir: Vector3<f32>,
        end_dir: Vector3<f32>,
    ) -> Self {
        Self::new_with_options(start, end, start_dir, end_dir, None, None, false, false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_options(
        start: Vector3<f32>,
        end: Vector3<f32>,
        start_dir: Vector3<f32>,
        end_dir: Vector3<f32>,
        start_tangent_strength: Option<f32>,
        end_tangent_strength: Option<f32>,
        relative_start_strength: bool,
        relative_end_strength: bool,
    ) -> Self {
        let dist = (start - end).norm();

        let mut start_strength = start_tangent_strength.unwrap_or(0.3 * dist);
        let mut end_strength = end_tangent_strength.unwrap_or(0.3 * dist);

        if relative_start_strength {
            start_strength *= dist;
        }
        if relative_end_strength {
            end_strength *= dist;
        }

        let pt1 = start;
        let pt2 = start + start_strength * start_dir.normalized();
        let pt3 = end - end_strength * end_dir.normalized();
        let pt4 = end;

        let control_points = vec![pt1, pt2, pt3, pt4];
        let bspline = ControlPointSpline::new(control_points);

        Self { bspline }
    }

    pub fn from_frames(start: LocalFrame, end: LocalFrame) -> Self {
        Self::from_frames_with_options(start, end, None, None, false, false)
    }

    pub fn from_frames_with_options(
        start: LocalFrame,
        end: LocalFrame,
        start_tangent_strength: Option<f32>,
        end_tangent_strength: Option<f32>,
        relative_start_strength: bool,
        relative_end_strength: bool,
    ) -> Self {
        Self::new_with_options(
            start.position(),
            end.position(),
            start.local_z(),
            end.local_z(),
            start_tangent_strength,
            end_tangent_strength,
            relative_start_strength,
            relative_end_strength,
        )
    }

    pub fn inner(&self) -> &ControlPointSpline {
        &self.bspline
    }
}

impl Spline for TangentialControlSpline {
    fn point_at(&self, length_ratio: f32) -> Vector3<f32> {
        self.bspline.point_at(length_ratio)
    }

    fn points(&self, samples: usize) -> Vec<Vector3<f32>> {
        self.bspline.points(samples)
    }
}
