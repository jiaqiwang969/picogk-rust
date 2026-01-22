//! Signed-distance splitting logic for TPMS fields.

/// Splitting logic interface (C# `ISplittingLogic` equivalent).
pub trait SplittingLogic: Send + Sync {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FullWallLogic;

impl SplittingLogic for FullWallLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        signed_distance.abs() - 0.5 * wall_thickness
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FullVoidLogic;

impl SplittingLogic for FullVoidLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        -(signed_distance.abs() - 0.5 * wall_thickness)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PositiveHalfWallLogic;

impl SplittingLogic for PositiveHalfWallLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        signed_distance.max(signed_distance.abs() - 0.5 * wall_thickness)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NegativeHalfWallLogic;

impl SplittingLogic for NegativeHalfWallLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        (-signed_distance).max(signed_distance.abs() - 0.5 * wall_thickness)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PositiveVoidLogic;

impl SplittingLogic for PositiveVoidLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        -(signed_distance.max(0.0) - 0.5 * wall_thickness)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NegativeVoidLogic;

impl SplittingLogic for NegativeVoidLogic {
    fn advanced_signed_distance(&self, signed_distance: f32, wall_thickness: f32) -> f32 {
        -((-signed_distance).max(0.0) - 0.5 * wall_thickness)
    }
}
