use nalgebra::Vector3;

use crate::beam_thickness::BeamThickness;
use crate::unit_cells::UnitCell;

/// Beam thickness based on the position within the current unit cell.
pub struct CellBasedBeamThickness {
    min_mm: f32,
    max_mm: f32,
    cell_center: Option<Vector3<f32>>,
    half_bbox_diag: Option<f32>,
}

impl CellBasedBeamThickness {
    pub fn new(min_mm: f32, max_mm: f32) -> Self {
        Self {
            min_mm,
            max_mm,
            cell_center: None,
            half_bbox_diag: None,
        }
    }
}

impl BeamThickness for CellBasedBeamThickness {
    fn update_cell(&mut self, cell: &dyn UnitCell) -> picogk::Result<()> {
        let center = cell.cell_center();
        let bbox = cell.cell_bounding();
        let diag = (bbox.max() - bbox.min()).norm();
        self.cell_center = Some(center);
        self.half_bbox_diag = Some(0.5 * diag);
        Ok(())
    }

    fn beam_thickness(&mut self, pt: Vector3<f32>) -> picogk::Result<f32> {
        let center = self.cell_center.ok_or_else(|| {
            picogk::Error::OperationFailed(
                "No unit cell specified (call update_cell first)".to_string(),
            )
        })?;
        let half_diag = self.half_bbox_diag.unwrap_or(0.0).max(f32::EPSILON);

        let dist = (pt - center).norm();
        let ratio = (dist / half_diag).clamp(0.0, 1.0);
        Ok(shapekernel::uf::trans_fixed(
            self.min_mm,
            self.max_mm,
            ratio,
        ))
    }
}
