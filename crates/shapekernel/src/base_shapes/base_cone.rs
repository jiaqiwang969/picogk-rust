use crate::base_shape::{BaseShape, VertexTransform};
use crate::base_shapes::BaseCylinder;
use crate::frames::LocalFrame;
use crate::modulations::SurfaceModulation;
use std::sync::Arc;

/// Simple cone shape with a linear radius distribution between start and end radius.
///
/// This is implemented as a thin wrapper over `BaseCylinder` with a radius modulation.
pub struct BaseCone {
    frame: LocalFrame,
    length_mm: f32,
    start_radius_mm: f32,
    end_radius_mm: f32,
    transform: VertexTransform,
}

impl BaseCone {
    pub fn new(
        frame: LocalFrame,
        length_mm: f32,
        start_radius_mm: f32,
        end_radius_mm: f32,
    ) -> Self {
        Self {
            frame,
            length_mm,
            start_radius_mm,
            end_radius_mm,
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    /// Build the underlying cylinder (without applying this cone's transformation).
    pub fn to_cylinder(&self) -> BaseCylinder {
        let mut cyl = BaseCylinder::new(self.frame, self.length_mm, self.start_radius_mm);
        let start = self.start_radius_mm;
        let end = self.end_radius_mm;
        cyl.set_radius(SurfaceModulation::new_func(move |_phi, lr| {
            let lr = lr.clamp(0.0, 1.0);
            start + lr * (end - start)
        }));
        cyl
    }
}

impl BaseShape for BaseCone {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mut cyl = self.to_cylinder();
        cyl.set_transformation(self.transform.clone());
        cyl.vox_construct()
    }
}
