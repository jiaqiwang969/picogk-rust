use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;

/// Constant beam thickness (independent of cell/boundary).
#[derive(Debug, Clone, Copy)]
pub struct ConstantBeamThickness {
    thickness_mm: f32,
}

impl ConstantBeamThickness {
    pub fn new(thickness_mm: f32) -> Self {
        Self { thickness_mm }
    }
}

impl BeamThickness for ConstantBeamThickness {
    fn beam_thickness(&mut self, _pt: Vector3<f32>) -> picogk::Result<f32> {
        Ok(self.thickness_mm)
    }
}
