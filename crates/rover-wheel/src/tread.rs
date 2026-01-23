use std::sync::Arc;

use nalgebra::Vector3;
use picogk::Voxels;
use shapekernel::prelude::*;
use shapekernel::utils::spline_operations;
use shapekernel::utils::vec_operations;

use crate::tread_patterns::TreadPattern;

pub struct WheelTread {
    frames: Frames,
    pattern: Arc<dyn TreadPattern>,
}

impl WheelTread {
    pub fn new(frames: Frames, pattern: Arc<dyn TreadPattern>) -> Self {
        Self { frames, pattern }
    }

    pub fn vox_get_profile(&self) -> picogk::Result<Voxels> {
        let ref_radius = 140.0f32;
        let contour_height = spline_operations::total_length(self.frames.points());

        let frames = self.frames.clone();
        let tread_trafo: VertexTransform = Arc::new(move |pt| {
            // Ported from C# `WheelTread.vecTreadTrafo`.
            let radius = vec_operations::radius(pt);
            let phi = vec_operations::phi(pt);
            let z = pt.z;

            let lr = z / contour_height;
            let frame = frames.local_frame(lr);

            let new_z = frame.position().z;
            let new_radius = vec_operations::radius(frame.position());

            let radial = frame.local_x();
            let d_radius = radius - ref_radius;

            let base = Vector3::new(new_radius, 0.0, new_z) + d_radius * radial;
            vec_operations::rotate_around_z(base, phi)
        });

        self.pattern
            .vox_construct(ref_radius, contour_height, tread_trafo)
    }

    pub fn vox_get_tread_layer(
        &self,
        outwards_thickness: f32,
        inwards_thickness: f32,
    ) -> picogk::Result<Voxels> {
        let base = BaseRevolve::new(
            LocalFrame::new(),
            self.frames.clone(),
            inwards_thickness,
            outwards_thickness,
        );
        let mut vox_base = base.vox_construct()?;

        let profile = self.vox_get_profile()?;
        vox_base.bool_subtract(&profile);
        Ok(vox_base)
    }
}
