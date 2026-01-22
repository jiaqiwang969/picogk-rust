//! ShapeKernel implicit helpers (ported from `ShapeKernel/Utilities/ImplicitUtility.cs`).

use nalgebra::Vector3;

/// Implicit gyroid pattern (unit-size based).
pub struct ImplicitGyroid {
    frequency_scale: f32,
    thickness_ratio: f32,
}

impl ImplicitGyroid {
    /// Create a gyroid implicit.
    ///
    /// * `unit_size_mm` controls the repeat length of the pattern.
    /// * `thickness_ratio` is a dimensionless wall thickness measure (see `thickness_ratio_for_wall_thickness`).
    pub fn new(unit_size_mm: f32, thickness_ratio: f32) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            thickness_ratio,
        }
    }

    /// Determine an approximate gyroid thickness ratio for a target physical wall thickness.
    pub fn thickness_ratio_for_wall_thickness(wall_thickness_mm: f32, unit_size_mm: f32) -> f32 {
        wall_thickness_mm * 10.0 / unit_size_mm
    }
}

impl picogk::Implicit for ImplicitGyroid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;
        let s = self.frequency_scale as f64;

        let dist = (s * x).sin() * (s * y).cos()
            + (s * y).sin() * (s * z).cos()
            + (s * z).sin() * (s * x).cos();

        (dist.abs() - 0.5 * self.thickness_ratio as f64) as f32
    }
}

/// Implicit sphere helper.
pub struct ImplicitSphere {
    centre: Vector3<f32>,
    radius: f32,
}

impl ImplicitSphere {
    pub fn new(centre: Vector3<f32>, radius: f32) -> Self {
        Self { centre, radius }
    }
}

impl picogk::Implicit for ImplicitSphere {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        (point - self.centre).norm() - self.radius
    }
}

/// Implicit genus helper.
pub struct ImplicitGenus {
    gap: f32,
}

impl ImplicitGenus {
    pub fn new(gap: f32) -> Self {
        Self { gap }
    }
}

impl picogk::Implicit for ImplicitGenus {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        // Matches the C# formula directly.
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;
        let gap = self.gap as f64;

        (2.0 * y * (y * y - 3.0 * x * x) * (1.0 - z * z) + (x * x + y * y).powi(2)
            - (9.0 * z * z - 1.0) * (1.0 - z * z)
            - gap) as f32
    }
}

/// Implicit super ellipsoid helper.
pub struct ImplicitSuperEllipsoid {
    ax: f32,
    ay: f32,
    az: f32,
    epsilon1: f32,
    epsilon2: f32,
    centre: Vector3<f32>,
}

impl ImplicitSuperEllipsoid {
    pub fn new(
        centre: Vector3<f32>,
        ax: f32,
        ay: f32,
        az: f32,
        epsilon1: f32,
        epsilon2: f32,
    ) -> Self {
        Self {
            ax,
            ay,
            az,
            epsilon1,
            epsilon2,
            centre,
        }
    }
}

impl picogk::Implicit for ImplicitSuperEllipsoid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        // Keep parity with C# sign convention: abs(point + centre) / a
        let dx = ((point.x + self.centre.x).abs() / self.ax) as f64;
        let dy = ((point.y + self.centre.y).abs() / self.ay) as f64;
        let dz = ((point.z + self.centre.z).abs() / self.az) as f64;

        let e1 = self.epsilon1 as f64;
        let e2 = self.epsilon2 as f64;

        let dist = (dx.powf(2.0 / e2) + dy.powf(2.0 / e2)).powf(e2 / e1) + dz.powf(2.0 / e1);
        (dist - 1.0) as f32
    }
}
