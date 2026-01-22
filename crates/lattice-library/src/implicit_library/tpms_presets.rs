//! TPMS preset implicits (ported from `ImplicitLibrary/TPMSPresets/*.cs`).

use nalgebra::Vector3;
use std::sync::Arc;

use crate::implicit_library::coordinate_trafo::CoordinateTrafo;
use crate::implicit_library::random_deformation_field::RandomDeformationField;
use crate::implicit_library::raw_tpms_patterns::RawTPMSPattern;
use crate::implicit_library::splitting_logic::SplittingLogic;
use crate::implicit_library::wall_thickness::WallThickness;

/// Implicit Schwarz Primitive pattern.
pub struct ImplicitSchwarzPrimitive {
    frequency_scale: f32,
    wall_thickness: f32,
}

impl ImplicitSchwarzPrimitive {
    pub fn new(unit_size_mm: f32, wall_thickness_mm: f32) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
        }
    }
}

impl picogk::Implicit for ImplicitSchwarzPrimitive {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let s = self.frequency_scale as f64;
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;
        let dist = (s * x).cos() + (s * y).cos() + (s * z).cos();
        (dist.abs() - 0.5 * self.wall_thickness as f64) as f32
    }
}

/// Implicit Schwarz Diamond pattern.
pub struct ImplicitSchwarzDiamond {
    frequency_scale: f32,
    wall_thickness: f32,
}

impl ImplicitSchwarzDiamond {
    pub fn new(unit_size_mm: f32, wall_thickness_mm: f32) -> Self {
        // Matches C#: internally halve the unit size by using 0.5 * (2pi)/unit_size.
        let frequency_scale = 0.5 * (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
        }
    }
}

impl picogk::Implicit for ImplicitSchwarzDiamond {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let s = self.frequency_scale as f64;
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;
        let dist = (s * x).cos() * (s * y).cos() * (s * z).cos()
            - (s * x).sin() * (s * y).sin() * (s * z).sin();
        (dist.abs() - 0.5 * self.wall_thickness as f64) as f32
    }
}

/// Implicit Lidinoid pattern.
pub struct ImplicitLidinoid {
    frequency_scale: f32,
    wall_thickness: f32,
}

impl ImplicitLidinoid {
    pub fn new(unit_size_mm: f32, wall_thickness_mm: f32) -> Self {
        // Matches C#: internally halve the unit size by using 0.5 * (2pi)/unit_size.
        let frequency_scale = 0.5 * (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
        }
    }
}

impl picogk::Implicit for ImplicitLidinoid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let s = self.frequency_scale as f64;
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;

        let dist = 0.5
            * ((2.0 * s * x).sin() * (s * y).cos() * (s * z).sin()
                + (2.0 * s * y).sin() * (s * z).cos() * (s * x).sin()
                + (2.0 * s * z).sin() * (s * x).cos() * (s * y).sin())
            - 0.5
                * ((2.0 * s * x).cos() * (2.0 * s * y).cos()
                    + (2.0 * s * y).cos() * (2.0 * s * z).cos()
                    + (2.0 * s * z).cos() * (2.0 * s * x).cos());

        (dist.abs() - 0.5 * self.wall_thickness as f64) as f32
    }
}

/// Implicit gyroid in a radial coordinate system (ported from C# `ImplicitRadialGyroid`).
pub struct ImplicitRadialGyroid {
    frequency_scale: f32,
    wall_thickness: f32,
    samples_per_round: u32,
}

impl ImplicitRadialGyroid {
    pub fn new(units_per_round: u32, unit_size_in_z_mm: f32, wall_thickness_mm: f32) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_in_z_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
            samples_per_round: units_per_round.max(1),
        }
    }
}

impl picogk::Implicit for ImplicitRadialGyroid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        // Map Cartesian point to cylindrical coordinates in the same way as C#.
        let radius = shapekernel::utils::vec_operations::radius(point);
        let d_phi = (2.0 * std::f32::consts::PI) / (self.samples_per_round as f32);
        let phi = shapekernel::utils::vec_operations::phi(point) + std::f32::consts::PI;
        let phi_intervals = phi / d_phi;
        let unit_size = (2.0 * std::f32::consts::PI) / self.frequency_scale;

        let x = radius as f64;
        let y = (phi_intervals * unit_size) as f64;
        let z = point.z as f64;
        let s = self.frequency_scale as f64;

        let dist = (s * x).sin() * (s * y).cos()
            + (s * y).sin() * (s * z).cos()
            + (s * z).sin() * (s * x).cos();
        (dist.abs() - 0.5 * self.wall_thickness as f64) as f32
    }
}

/// Gyroid split into alternating wall regions (ported from C# `ImplicitSplitWallGyroid`).
pub struct ImplicitSplitWallGyroid {
    frequency_scale: f32,
    wall_thickness: f32,
    side: bool,
}

impl ImplicitSplitWallGyroid {
    pub fn new(unit_size_mm: f32, wall_thickness_mm: f32, side: bool) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
            side,
        }
    }
}

impl picogk::Implicit for ImplicitSplitWallGyroid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let s = self.frequency_scale as f64;
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;

        let dist = (s * x).sin() * (s * y).cos()
            + (s * y).sin() * (s * z).cos()
            + (s * z).sin() * (s * x).cos();

        if self.side {
            (dist.max(dist.abs() - 0.5 * self.wall_thickness as f64)) as f32
        } else {
            ((-dist).max(dist.abs() - 0.5 * self.wall_thickness as f64)) as f32
        }
    }
}

/// Gyroid split into alternating void regions (ported from C# `ImplicitSplitVoidGyroid`).
pub struct ImplicitSplitVoidGyroid {
    frequency_scale: f32,
    wall_thickness: f32,
    side: bool,
}

impl ImplicitSplitVoidGyroid {
    pub fn new(unit_size_mm: f32, wall_thickness_mm: f32, side: bool) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
            side,
        }
    }
}

impl picogk::Implicit for ImplicitSplitVoidGyroid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let s = self.frequency_scale as f64;
        let x = point.x as f64;
        let y = point.y as f64;
        let z = point.z as f64;

        let dist = (s * x).sin() * (s * y).cos()
            + (s * y).sin() * (s * z).cos()
            + (s * z).sin() * (s * x).cos();

        let final_dist = if self.side {
            (0.0f64).max(dist) - 0.5 * self.wall_thickness as f64
        } else {
            (0.0f64).max(-dist) - 0.5 * self.wall_thickness as f64
        };
        (-final_dist) as f32
    }
}

/// Randomized Schwarz Primitive (ported from C# `ImplicitRandomizedSchwarzPrimitive`).
pub struct ImplicitRandomizedSchwarzPrimitive {
    frequency_scale: f32,
    wall_thickness: f32,
    field: Arc<RandomDeformationField>,
}

impl ImplicitRandomizedSchwarzPrimitive {
    pub fn new(
        unit_size_mm: f32,
        wall_thickness_mm: f32,
        field: Arc<RandomDeformationField>,
    ) -> Self {
        let frequency_scale = (2.0 * std::f32::consts::PI) / unit_size_mm;
        Self {
            frequency_scale,
            wall_thickness: wall_thickness_mm,
            field,
        }
    }
}

impl picogk::Implicit for ImplicitRandomizedSchwarzPrimitive {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let noise = self.field.get_data(point);
        let p = point + noise;

        let s = self.frequency_scale as f64;
        let x = p.x as f64;
        let y = p.y as f64;
        let z = p.z as f64;

        let dist = (s * x).cos() + (s * y).cos() + (s * z).cos();
        (dist.abs() - 0.5 * self.wall_thickness as f64) as f32
    }
}

/// Modular implicit that composes raw TPMS pattern, coordinate transformation, splitting logic, and wall thickness.
pub struct ImplicitModular {
    wall_thickness: Arc<dyn WallThickness>,
    raw_tpms: Arc<dyn RawTPMSPattern>,
    coordinate_trafo: Arc<dyn CoordinateTrafo>,
    splitting_logic: Arc<dyn SplittingLogic>,
}

impl ImplicitModular {
    pub fn new(
        raw_tpms: Arc<dyn RawTPMSPattern>,
        wall_thickness: Arc<dyn WallThickness>,
        coordinate_trafo: Arc<dyn CoordinateTrafo>,
        splitting_logic: Arc<dyn SplittingLogic>,
    ) -> Self {
        Self {
            wall_thickness,
            raw_tpms,
            coordinate_trafo,
            splitting_logic,
        }
    }
}

impl picogk::Implicit for ImplicitModular {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let p = self.coordinate_trafo.apply(point);
        let raw_sd = self.raw_tpms.signed_distance(p.x, p.y, p.z);
        let wall = self.wall_thickness.wall_thickness(point);
        self.splitting_logic.advanced_signed_distance(raw_sd, wall)
    }
}
