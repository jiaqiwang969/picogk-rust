use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;

/// Beam thickness based on distance to a bounding voxel surface (thicker near the boundary).
pub struct BoundaryBeamThickness {
    min_mm: f32,
    max_mm: f32,
    bounding: Option<picogk::Voxels>,
}

impl BoundaryBeamThickness {
    pub fn new(min_mm: f32, max_mm: f32) -> Self {
        Self {
            min_mm,
            max_mm,
            bounding: None,
        }
    }
}

impl BeamThickness for BoundaryBeamThickness {
    fn set_bounding_voxels(&mut self, voxels: &picogk::Voxels) -> picogk::Result<()> {
        self.bounding = Some(voxels.try_clone()?);
        Ok(())
    }

    fn beam_thickness(&mut self, pt: Vector3<f32>) -> picogk::Result<f32> {
        let vox = self.bounding.as_ref().ok_or_else(|| {
            picogk::Error::OperationFailed(
                "No boundary voxels specified (call set_bounding_voxels)".to_string(),
            )
        })?;

        let surf = vox.closest_point_on_surface(pt).ok_or_else(|| {
            picogk::Error::OperationFailed("No closest point found on boundary surface".to_string())
        })?;

        let dist = (surf - pt).norm();
        Ok(shapekernel::uf::trans_smooth(
            self.max_mm,
            self.min_mm,
            dist,
            15.0,
            5.0,
        ))
    }
}
