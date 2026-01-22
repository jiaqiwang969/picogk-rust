use nalgebra::Vector3;

use crate::unit_cells::UnitCell;

/// Simple unit cell with 8 corner points (a cuboid).
#[derive(Debug, Clone)]
pub struct CuboidCell {
    corner_points: Vec<Vector3<f32>>,
    center: Vector3<f32>,
    bbox: picogk::BBox3,
}

impl CuboidCell {
    /// Construct a cuboid cell from 8 corner points.
    ///
    /// Corner ordering follows the C# implementation:
    /// lower corners 1-4, upper corners 5-8.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        corner_01: Vector3<f32>,
        corner_02: Vector3<f32>,
        corner_03: Vector3<f32>,
        corner_04: Vector3<f32>,
        corner_05: Vector3<f32>,
        corner_06: Vector3<f32>,
        corner_07: Vector3<f32>,
        corner_08: Vector3<f32>,
    ) -> Self {
        let corner_points = vec![
            corner_01, corner_02, corner_03, corner_04, corner_05, corner_06, corner_07, corner_08,
        ];

        let mut min = Vector3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut max = Vector3::new(f32::MIN, f32::MIN, f32::MIN);
        let mut center = Vector3::zeros();
        for &p in &corner_points {
            center += p;
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            min.z = min.z.min(p.z);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
            max.z = max.z.max(p.z);
        }
        center /= corner_points.len() as f32;
        let bbox = picogk::BBox3::new(min, max);

        Self {
            corner_points,
            center,
            bbox,
        }
    }
}

impl UnitCell for CuboidCell {
    fn corner_points(&self) -> &[Vector3<f32>] {
        &self.corner_points
    }

    fn cell_center(&self) -> Vector3<f32> {
        self.center
    }

    fn cell_bounding(&self) -> picogk::BBox3 {
        self.bbox
    }

    #[cfg(not(feature = "no-native"))]
    fn preview_unit_cell(&self) -> picogk::Result<()> {
        // Wireframe. Matches the C# `PreviewUnitCell` helper.
        let clr = shapekernel::cp::clr_black();

        let p = &self.corner_points;
        shapekernel::sh::preview_line(&[p[0], p[1], p[2], p[3], p[0]], clr)?;
        shapekernel::sh::preview_line(&[p[4], p[5], p[6], p[7], p[4]], clr)?;
        shapekernel::sh::preview_line(&[p[0], p[4]], clr)?;
        shapekernel::sh::preview_line(&[p[1], p[5]], clr)?;
        shapekernel::sh::preview_line(&[p[2], p[6]], clr)?;
        shapekernel::sh::preview_line(&[p[3], p[7]], clr)?;

        Ok(())
    }
}
