//! Wall thickness distributions for implicit TPMS patterns.

use nalgebra::Vector3;

/// Wall thickness interface (reuses the idea of C# `IBeamThickness`, but is immutable in Rust
/// so it can be used inside `picogk::Implicit::signed_distance` safely).
pub trait WallThickness: Send + Sync {
    fn wall_thickness(&self, pt: Vector3<f32>) -> f32;
}

/// Constant wall thickness.
#[derive(Debug, Clone, Copy)]
pub struct ConstantWallThickness {
    thickness_mm: f32,
}

impl ConstantWallThickness {
    pub fn new(thickness_mm: f32) -> Self {
        Self { thickness_mm }
    }
}

impl WallThickness for ConstantWallThickness {
    fn wall_thickness(&self, _pt: Vector3<f32>) -> f32 {
        self.thickness_mm
    }
}

/// Wall thickness based on a global function of absolute coordinates (ported from `GlobalFuncBeamThickness`).
#[derive(Debug, Clone, Copy)]
pub struct GlobalFuncWallThickness {
    min_mm: f32,
    max_mm: f32,
}

impl GlobalFuncWallThickness {
    pub fn new(min_mm: f32, max_mm: f32) -> Self {
        Self { min_mm, max_mm }
    }
}

impl WallThickness for GlobalFuncWallThickness {
    fn wall_thickness(&self, pt: Vector3<f32>) -> f32 {
        let ratio = (0.02 * pt.x).clamp(0.0, 1.0);
        shapekernel::uf::trans_fixed(self.min_mm, self.max_mm, ratio)
    }
}

/// Wall thickness based on distance to a bounding voxel surface.
pub struct BoundaryWallThickness {
    min_mm: f32,
    max_mm: f32,
    bounding: picogk::Voxels,
}

impl BoundaryWallThickness {
    pub fn new(min_mm: f32, max_mm: f32, bounding: &picogk::Voxels) -> picogk::Result<Self> {
        Ok(Self {
            min_mm,
            max_mm,
            bounding: bounding.try_clone()?,
        })
    }
}

impl WallThickness for BoundaryWallThickness {
    fn wall_thickness(&self, pt: Vector3<f32>) -> f32 {
        let dist = self
            .bounding
            .closest_point_on_surface(pt)
            .map(|surf| (surf - pt).norm())
            .unwrap_or(f32::MAX);
        shapekernel::uf::trans_smooth(self.max_mm, self.min_mm, dist, 15.0, 5.0)
    }
}
