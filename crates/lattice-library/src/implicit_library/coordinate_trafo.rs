//! Coordinate transformations used for TPMS sampling.

use nalgebra::Vector3;
use std::sync::Arc;

/// Coordinate transformation interface (C# `ICoordinateTrafo` equivalent).
pub trait CoordinateTrafo: Send + Sync {
    fn apply(&self, pt: Vector3<f32>) -> Vector3<f32>;
}

/// Scale coordinates by per-axis unit sizes.
#[derive(Debug, Clone, Copy)]
pub struct ScaleTrafo {
    unit_x: f32,
    unit_y: f32,
    unit_z: f32,
}

impl ScaleTrafo {
    pub fn new(unit_x: f32, unit_y: f32, unit_z: f32) -> Self {
        Self {
            unit_x,
            unit_y,
            unit_z,
        }
    }
}

impl CoordinateTrafo for ScaleTrafo {
    fn apply(&self, pt: Vector3<f32>) -> Vector3<f32> {
        Vector3::new(pt.x / self.unit_x, pt.y / self.unit_y, pt.z / self.unit_z)
    }
}

/// Functional scale transformation (ported from C# `FunctionalScaleTrafo`).
#[derive(Debug, Default, Clone, Copy)]
pub struct FunctionalScaleTrafo;

impl CoordinateTrafo for FunctionalScaleTrafo {
    fn apply(&self, pt: Vector3<f32>) -> Vector3<f32> {
        let ratio = (pt.z / 50.0).clamp(0.0, 1.0);
        let scale = shapekernel::uf::trans_fixed(20.0, 5.0, ratio);
        Vector3::new(pt.x / scale, pt.y / scale, 10.0)
    }
}

/// Cylindrical/radial coordinate transformation.
#[derive(Debug, Clone, Copy)]
pub struct RadialTrafo {
    samples_per_round: u32,
    d_phi_per_z: f32,
}

impl RadialTrafo {
    pub fn new(samples_per_round: u32, d_phi_per_z: f32) -> Self {
        Self {
            samples_per_round: samples_per_round.max(1),
            d_phi_per_z,
        }
    }
}

impl CoordinateTrafo for RadialTrafo {
    fn apply(&self, pt: Vector3<f32>) -> Vector3<f32> {
        let z = pt.z;
        let radius = shapekernel::utils::vec_operations::radius(pt);
        let phi = shapekernel::utils::vec_operations::phi(pt) + self.d_phi_per_z * z;
        Vector3::new(radius, self.samples_per_round as f32 * phi, z)
    }
}

/// Apply multiple transformations sequentially.
pub struct CombinedTrafo {
    trafos: Vec<Arc<dyn CoordinateTrafo>>,
}

impl CombinedTrafo {
    pub fn new(trafos: Vec<Arc<dyn CoordinateTrafo>>) -> Self {
        Self { trafos }
    }
}

impl CoordinateTrafo for CombinedTrafo {
    fn apply(&self, mut pt: Vector3<f32>) -> Vector3<f32> {
        for t in &self.trafos {
            pt = t.apply(pt);
        }
        pt
    }
}
