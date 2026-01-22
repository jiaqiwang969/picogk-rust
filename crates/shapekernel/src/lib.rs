//! LEAP71 ShapeKernel (Rust)
//!
//! This crate ports the LEAP71 ShapeKernel from C# to Rust on top of the
//! `picogk` geometry kernel.

pub mod base_shape;
pub mod base_shapes;
pub mod cp;
pub mod frames;
pub mod implicits;
pub mod measure;
pub mod modulations;
pub mod sh;
pub mod splines;
pub mod uf;
pub mod utils;
pub mod visualizations;

/// Convenience imports for typical ShapeKernel usage.
pub mod prelude {
    pub use crate::base_shape::{
        BaseShape, LatticeBaseShape, MeshBaseShape, SpineBaseShape, SurfaceBaseShape,
    };
    pub use crate::base_shapes::{
        BaseBox, BaseCone, BaseCylinder, BaseLens, BaseLogoBox, BasePipe, BasePipeSegment,
        BaseRevolve, BaseRing, BaseSphere, LatticeManifold, LatticePipe, PipeSegmentMethod,
    };
    pub use crate::frames::{Frames, FramesType, LocalFrame};
    pub use crate::implicits::{
        ImplicitGenus, ImplicitGyroid, ImplicitSphere, ImplicitSuperEllipsoid,
    };
    pub use crate::measure::Measure;
    pub use crate::modulations::{LineModulation, SurfaceModulation, SurfaceModulationLine};
    pub use crate::splines::{
        ControlPointSpline, ControlPointSurface, CylindricalControlSpline, CylindricalDirection,
        Spline, SplineEnds, SurfaceEnds, TangentialControlSpline,
    };
    pub use crate::uf;
    pub use crate::utils::{no_transform, VertexTransform};
    pub use crate::visualizations::*;

    pub use nalgebra::Vector3;
    pub use picogk::{Library, Result};
}

pub use base_shape::SpineBaseShape;
pub use base_shape::{BaseShape, LatticeBaseShape, MeshBaseShape, SurfaceBaseShape};
pub use base_shapes::{
    BaseBox, BaseCone, BaseCylinder, BaseLens, BaseLogoBox, BasePipe, BasePipeSegment, BaseRevolve,
    BaseRing, BaseSphere, LatticeManifold, LatticePipe, PipeSegmentMethod,
};
pub use frames::{Frames, FramesType, LocalFrame};
pub use implicits::{ImplicitGenus, ImplicitGyroid, ImplicitSphere, ImplicitSuperEllipsoid};
pub use measure::Measure;
pub use modulations::{LineModulation, SurfaceModulation, SurfaceModulationLine};
pub use splines::{
    ControlPointSpline, ControlPointSurface, CylindricalControlSpline, CylindricalDirection,
    Spline, SplineEnds, SurfaceEnds, TangentialControlSpline,
};
pub use uf as Uf;
pub use utils::{no_transform, VertexTransform};
