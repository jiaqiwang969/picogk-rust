//! Raw TPMS patterns (normalized signed distance fields).

use std::sync::Arc;

/// Raw TPMS pattern interface (C# `IRawTPMSPattern` equivalent).
pub trait RawTPMSPattern: Send + Sync {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32;
}

/// Raw gyroid TPMS (unit period; coordinates are assumed scaled externally).
#[derive(Debug, Default, Clone, Copy)]
pub struct RawGyroidTPMSPattern;

impl RawTPMSPattern for RawGyroidTPMSPattern {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32 {
        const S: f32 = 2.0 * std::f32::consts::PI;
        (S * x).sin() * (S * y).cos()
            + (S * y).sin() * (S * z).cos()
            + (S * z).sin() * (S * x).cos()
    }
}

/// Raw lidinoid TPMS (higher inherent frequency; uses 0.5 * 2pi like C#).
#[derive(Debug, Default, Clone, Copy)]
pub struct RawLidinoidTPMSPattern;

impl RawTPMSPattern for RawLidinoidTPMSPattern {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32 {
        const S: f32 = 0.5 * (2.0 * std::f32::consts::PI);
        0.5 * ((2.0 * S * x).sin() * (S * y).cos() * (S * z).sin()
            + (2.0 * S * y).sin() * (S * z).cos() * (S * x).sin()
            + (2.0 * S * z).sin() * (S * x).cos() * (S * y).sin())
            - 0.5
                * ((2.0 * S * x).cos() * (2.0 * S * y).cos()
                    + (2.0 * S * y).cos() * (2.0 * S * z).cos()
                    + (2.0 * S * z).cos() * (2.0 * S * x).cos())
    }
}

/// Raw Schwarz Primitive TPMS.
#[derive(Debug, Default, Clone, Copy)]
pub struct RawSchwarzPrimitiveTPMSPattern;

impl RawTPMSPattern for RawSchwarzPrimitiveTPMSPattern {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32 {
        const S: f32 = 2.0 * std::f32::consts::PI;
        (S * x).cos() + (S * y).cos() + (S * z).cos()
    }
}

/// Raw Schwarz Diamond TPMS.
#[derive(Debug, Default, Clone, Copy)]
pub struct RawSchwarzDiamondTPMSPattern;

impl RawTPMSPattern for RawSchwarzDiamondTPMSPattern {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32 {
        const S: f32 = 0.5 * (2.0 * std::f32::consts::PI);
        (S * x).cos() * (S * y).cos() * (S * z).cos()
            - (S * x).sin() * (S * y).sin() * (S * z).sin()
    }
}

/// Smooth transition between two TPMS patterns (C# `RawTransitionTPMSPattern`).
pub struct RawTransitionTPMSPattern {
    tpms_01: Arc<dyn RawTPMSPattern>,
    tpms_02: Arc<dyn RawTPMSPattern>,
}

impl Default for RawTransitionTPMSPattern {
    fn default() -> Self {
        Self {
            tpms_01: Arc::new(RawSchwarzDiamondTPMSPattern),
            tpms_02: Arc::new(RawSchwarzPrimitiveTPMSPattern),
        }
    }
}

impl RawTransitionTPMSPattern {
    pub fn new(tpms_01: Arc<dyn RawTPMSPattern>, tpms_02: Arc<dyn RawTPMSPattern>) -> Self {
        Self { tpms_01, tpms_02 }
    }
}

impl RawTPMSPattern for RawTransitionTPMSPattern {
    fn signed_distance(&self, x: f32, y: f32, z: f32) -> f32 {
        let d1 = self.tpms_01.signed_distance(x, y, z);
        let d2 = self.tpms_02.signed_distance(x, y, z);
        let ratio = ((x + 2.0) / 5.0).clamp(0.0, 1.0);
        shapekernel::uf::trans_fixed(d1, d2, ratio)
    }
}
