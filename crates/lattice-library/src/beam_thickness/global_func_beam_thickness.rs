use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;

/// Beam thickness based on a global function of absolute coordinates.
pub struct GlobalFuncBeamThickness {
    min_mm: f32,
    max_mm: f32,
}

impl GlobalFuncBeamThickness {
    pub fn new(min_mm: f32, max_mm: f32) -> Self {
        Self { min_mm, max_mm }
    }
}

impl BeamThickness for GlobalFuncBeamThickness {
    fn beam_thickness(&mut self, pt: Vector3<f32>) -> picogk::Result<f32> {
        let ratio = (0.02 * pt.x).clamp(0.0, 1.0);
        Ok(shapekernel::uf::trans_fixed(
            self.min_mm,
            self.max_mm,
            ratio,
        ))
    }
}
