use crate::base_shape::{BaseShape, LatticeBaseShape, SpineBaseShape, VertexTransform};
use crate::frames::{Frames, LocalFrame};
use crate::modulations::LineModulation;
use nalgebra::Vector3;
use std::sync::Arc;

/// A round “pipe” built as a lattice (beam chain) along a spine.
pub struct LatticePipe {
    radius_modulation: LineModulation,
    length_steps: u32,
    frames: Frames,
    transform: VertexTransform,
}

impl LatticePipe {
    pub fn new(frame: LocalFrame, length_mm: f32, radius_mm: f32) -> Self {
        Self {
            frames: Frames::new(length_mm, frame, 1.0),
            length_steps: 100,
            radius_modulation: LineModulation::new_const(radius_mm),
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn from_frames(frames: Frames, radius_mm: f32) -> Self {
        Self {
            frames,
            length_steps: 500,
            radius_modulation: LineModulation::new_const(radius_mm),
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_radius(&mut self, modulation: LineModulation) {
        self.radius_modulation = modulation;
    }

    pub fn set_length_steps(&mut self, steps: u32) {
        self.length_steps = steps.max(2);
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    fn radius_at(&self, length_ratio: f32) -> f32 {
        self.radius_modulation.get(length_ratio)
    }
}

impl LatticeBaseShape for LatticePipe {
    fn lat_construct(&self) -> picogk::Result<picogk::Lattice> {
        let mut lattice = picogk::Lattice::new()?;

        for i in 1..self.length_steps as i32 {
            // Match the original C# implementation (uses 1/length_steps, not 1/(length_steps-1)).
            let lr0 = 1.0 / self.length_steps as f32 * (i - 1) as f32;
            let lr1 = 1.0 / self.length_steps as f32 * i as f32;

            let p0 = self.vec_get_spine_point(lr0);
            let p1 = self.vec_get_spine_point(lr1);

            let r0 = self.radius_at(lr0);
            let r1 = self.radius_at(lr1);

            lattice.add_beam(p0, p1, r0, r1);
        }

        Ok(lattice)
    }
}

impl BaseShape for LatticePipe {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let lattice = self.lat_construct()?;
        picogk::Voxels::from_lattice(&lattice)
    }
}

impl SpineBaseShape for LatticePipe {
    fn vec_get_spine_point(&self, ratio: f32) -> Vector3<f32> {
        let pt = self.frames.vec_get_spine_along_length(ratio);
        (self.transform)(pt)
    }
}
