use std::sync::Arc;

use nalgebra::Vector3;
use picogk::{Result, Vector3Ext, Voxels};
use shapekernel::prelude::*;
use shapekernel::utils::{spline_operations, vec_operations};

#[derive(Debug, Clone)]
pub struct RoverWheelData {
    pub hub_radius_mm: f32,
    pub outer_radius_mm: f32,
    pub ref_width_mm: f32,

    pub upper_height_frames: Frames,
    pub lower_height_frames: Frames,
    pub inner_radius_frames: Frames,
    pub outer_radius_frames: Frames,
}

#[derive(Debug, Clone)]
pub struct WheelLayer {
    pub wheel: Arc<RoverWheelData>,
    pub start_length_ratio: f32,
    pub end_length_ratio: f32,
}

impl WheelLayer {
    pub fn new(wheel: Arc<RoverWheelData>, start_length_ratio: f32, end_length_ratio: f32) -> Self {
        Self {
            wheel,
            start_length_ratio,
            end_length_ratio,
        }
    }
}

impl RoverWheelData {
    /// Ported from C# `RoverWheel.vecGetWheelLayerTrafo`.
    pub fn vec_get_wheel_layer_trafo(&self, pt: Vector3<f32>) -> Vector3<f32> {
        let radius = vec_operations::radius(pt);
        let phi = vec_operations::phi(pt);
        let height_ratio = pt.z / self.ref_width_mm;
        let length_ratio =
            (radius - self.hub_radius_mm) / (self.outer_radius_mm - self.hub_radius_mm);

        let mut new_pt = self.vec_get_inner_pt(height_ratio, length_ratio);
        new_pt = vec_operations::rotate_around_z(new_pt, phi);
        new_pt
    }

    fn vec_get_inner_pt(&self, height_ratio: f32, length_ratio: f32) -> Vector3<f32> {
        // Ported from C# `RoverWheel.vecGetInnerPt`.
        let upper = self
            .upper_height_frames
            .vec_get_spine_along_length(length_ratio);
        let lower = self
            .lower_height_frames
            .vec_get_spine_along_length(length_ratio);

        let outer = self
            .outer_radius_frames
            .vec_get_spine_along_length(height_ratio);
        let inner = self
            .inner_radius_frames
            .vec_get_spine_along_length(height_ratio);

        let inner_ref0 = self.inner_radius_frames.vec_get_spine_along_length(0.0);
        let inner_ref1 = self.inner_radius_frames.vec_get_spine_along_length(1.0);
        let outer_ref0 = self.outer_radius_frames.vec_get_spine_along_length(0.0);
        let outer_ref1 = self.outer_radius_frames.vec_get_spine_along_length(1.0);

        let inner_ref = inner_ref0 + height_ratio * (inner_ref1 - inner_ref0);
        let outer_ref = outer_ref0 + height_ratio * (outer_ref1 - outer_ref0);

        let d_inner = inner - inner_ref;
        let d_outer = outer - outer_ref;

        let d = d_inner + length_ratio * (d_outer - d_inner);
        let reference = lower + height_ratio * (upper - lower);
        reference + d
    }

    pub fn wheel_layer_transform(self: &Arc<Self>) -> VertexTransform {
        let wheel = Arc::clone(self);
        Arc::new(move |pt| wheel.vec_get_wheel_layer_trafo(pt))
    }

    /// Ported from C# `RoverWheel.voxGetLayer(start, end)`.
    pub fn vox_get_layer(
        self: &Arc<Self>,
        start_length_ratio: f32,
        end_length_ratio: f32,
    ) -> Result<Voxels> {
        let ref_inner_radius =
            self.hub_radius_mm + start_length_ratio * (self.outer_radius_mm - self.hub_radius_mm);
        let ref_outer_radius =
            self.hub_radius_mm + end_length_ratio * (self.outer_radius_mm - self.hub_radius_mm);

        let mut layer = BasePipe::new(
            LocalFrame::new(),
            self.ref_width_mm,
            ref_inner_radius,
            ref_outer_radius,
        );
        layer.set_length_steps(100);
        layer.set_radial_steps(100);
        layer.set_polar_steps(100);
        layer.set_transformation(self.wheel_layer_transform());
        layer.vox_construct()
    }

    pub fn vox_get_layer_struct(self: &Arc<Self>, layer: &WheelLayer) -> Result<Voxels> {
        self.vox_get_layer(layer.start_length_ratio, layer.end_length_ratio)
    }

    pub fn build_outer_frames(
        hub_radius_mm: f32,
        outer_radius_mm: f32,
        full_upper_height_points: &[Vector3<f32>],
        full_lower_height_points: &[Vector3<f32>],
    ) -> (Frames, Frames, Frames) {
        // Ported from C# `RoverWheel.SetOuterPoints` (core contour logic).

        let upper_src =
            &full_upper_height_points[..full_upper_height_points.len().saturating_sub(2)];
        let lower_src =
            &full_lower_height_points[..full_lower_height_points.len().saturating_sub(2)];

        let mut upper_contour = Vec::with_capacity(upper_src.len());
        for &p in upper_src {
            let new_z = p.x;
            let new_x = p.z * (outer_radius_mm - hub_radius_mm) + hub_radius_mm;
            upper_contour.push(Vector3::new(new_x, 0.0, new_z));
        }
        upper_contour = spline_operations::reparameterize_by_spacing(&upper_contour, 1.0);

        let mut lower_contour = Vec::with_capacity(lower_src.len());
        for &p in lower_src {
            let new_z = p.x;
            let new_x = p.z * (outer_radius_mm - hub_radius_mm) + hub_radius_mm;
            lower_contour.push(Vector3::new(new_x, 0.0, new_z));
        }
        lower_contour = spline_operations::reparameterize_by_spacing(&lower_contour, 1.0);

        let tread_dir = Vector3::z();
        let rim_dir = Vector3::x();

        let mut outer_radius_points: Vec<Vector3<f32>> = Vec::new();
        let mut upper_height_points: Vec<Vector3<f32>> = Vec::new();
        let mut lower_height_points: Vec<Vector3<f32>> = Vec::new();

        let mut tread = false;
        for i in 1..upper_contour.len().saturating_sub(1) {
            let pt = upper_contour[i];
            let contour = (upper_contour[i - 1] - upper_contour[i + 1]).normalized();
            let rim_align = contour.dot(&rim_dir).abs();
            let tread_align = contour.dot(&tread_dir).abs();

            if tread_align > rim_align {
                tread = true;
            }
            if tread {
                outer_radius_points.push(pt);
            } else {
                upper_height_points.push(pt);
            }
        }

        let mut counter = 0usize;
        // Iterate backwards, skipping endpoints (matches C# `Count - 2` down to `1`).
        if lower_contour.len() >= 3 {
            for i in (1..=lower_contour.len() - 2).rev() {
                let pt = lower_contour[i];
                let contour = (lower_contour[i + 1] - lower_contour[i - 1]).normalized();
                let rim_align = contour.dot(&rim_dir).abs();
                let tread_align = contour.dot(&tread_dir).abs();

                if counter > 20 && tread_align < rim_align {
                    tread = false;
                }
                if tread {
                    outer_radius_points.push(pt);
                } else {
                    lower_height_points.insert(0, pt);
                }
                counter += 1;
            }
        }

        upper_height_points =
            spline_operations::reparameterize_by_spacing(&upper_height_points, 1.0);
        lower_height_points =
            spline_operations::reparameterize_by_spacing(&lower_height_points, 1.0);
        outer_radius_points =
            spline_operations::reparameterize_by_spacing(&outer_radius_points, 1.0);

        let outer_frames =
            Frames::from_points_type(&outer_radius_points, FramesType::MinRotation, 0.5);
        let upper_frames =
            Frames::from_points_type(&upper_height_points, FramesType::MinRotation, 0.5);
        let lower_frames =
            Frames::from_points_type(&lower_height_points, FramesType::MinRotation, 0.5);

        (outer_frames, upper_frames, lower_frames)
    }
}
