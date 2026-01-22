use crate::base_shape::{BaseShape, LatticeBaseShape, SpineBaseShape, VertexTransform};
use crate::frames::{Frames, LocalFrame};
use crate::modulations::LineModulation;
use nalgebra::Vector3;
use std::sync::Arc;

/// A manifold-style lattice pipe with teardrop-like printable tips.
pub struct LatticeManifold {
    radius_modulation: LineModulation,
    length_steps: u32,
    frames: Frames,
    min_printable_radius_mm: f32,
    max_overhang_angle_deg: f32,
    extend_both_sides: bool,
    transform: VertexTransform,
}

impl LatticeManifold {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        radius_mm: f32,
        max_overhang_angle_deg: f32,
        extend_both_sides: bool,
        min_printable_radius_mm: f32,
    ) -> Self {
        Self {
            frames: Frames::new(length_mm, frame, 1.0),
            length_steps: 100,
            radius_modulation: LineModulation::new_const(radius_mm),
            min_printable_radius_mm,
            max_overhang_angle_deg,
            extend_both_sides,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn from_frames(
        frames: Frames,
        radius_mm: f32,
        max_overhang_angle_deg: f32,
        extend_both_sides: bool,
        min_printable_radius_mm: f32,
    ) -> Self {
        Self {
            frames,
            length_steps: 500,
            radius_modulation: LineModulation::new_const(radius_mm),
            min_printable_radius_mm,
            max_overhang_angle_deg,
            extend_both_sides,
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

    fn add_tip(
        &self,
        lattice: &mut picogk::Lattice,
        pt: Vector3<f32>,
        beam_radius: f32,
        z_positive: bool,
    ) {
        // Teardrop shape calculations:
        // https://de.wikipedia.org/wiki/Kreissegment
        let half_alpha_deg = 90.0 - self.max_overhang_angle_deg;
        let half_alpha = half_alpha_deg / 180.0 * std::f32::consts::PI;

        let r = beam_radius;
        let h = r * (1.0 - half_alpha.cos());
        let s = 2.0 * r * half_alpha.sin();
        let tip_len = half_alpha.tan() * (0.5 * s - self.min_printable_radius_mm);

        if z_positive {
            let mid = pt + (r - h) * Vector3::z();
            let tip = mid + tip_len * Vector3::z();
            lattice.add_beam_with_cap(mid, tip, 0.5 * s, self.min_printable_radius_mm, false);
        } else {
            let mid = pt - (r - h) * Vector3::z();
            let tip = mid - tip_len * Vector3::z();
            lattice.add_beam_with_cap(mid, tip, 0.5 * s, self.min_printable_radius_mm, false);
        }
    }
}

impl LatticeBaseShape for LatticeManifold {
    fn lat_construct(&self) -> picogk::Result<picogk::Lattice> {
        let mut lattice = picogk::Lattice::new()?;

        for i in 0..self.length_steps as i32 {
            // Match the original C# implementation (uses 1/length_steps).
            let lr = 1.0 / self.length_steps as f32 * i as f32;
            let pt = self.vec_get_spine_point(lr);
            let beam = self.radius_at(lr);

            // Add “round pipe point” (degenerate beam at a point).
            lattice.add_beam(pt, pt, beam, beam);

            // Add tips.
            self.add_tip(&mut lattice, pt, beam, true);
            if self.extend_both_sides {
                self.add_tip(&mut lattice, pt, beam, false);
            }
        }

        Ok(lattice)
    }
}

impl BaseShape for LatticeManifold {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let lattice = self.lat_construct()?;
        picogk::Voxels::from_lattice(&lattice)
    }
}

impl SpineBaseShape for LatticeManifold {
    fn vec_get_spine_point(&self, ratio: f32) -> Vector3<f32> {
        let pt = self.frames.vec_get_spine_along_length(ratio);
        (self.transform)(pt)
    }
}
