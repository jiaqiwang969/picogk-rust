use nalgebra::Vector3;
use std::sync::Arc;

/// Point-wise vertex transformation applied during shape construction.
pub type VertexTransform = Arc<dyn Fn(Vector3<f32>) -> Vector3<f32> + Send + Sync>;

/// Identity vertex transformation.
pub fn no_transform(pt: Vector3<f32>) -> Vector3<f32> {
    pt
}

/// A ShapeKernel primitive that can be voxelized.
pub trait BaseShape {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels>;
}

/// A ShapeKernel primitive that can be converted to a mesh.
pub trait MeshBaseShape {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh>;
}

/// A ShapeKernel primitive that can be constructed as a lattice.
pub trait LatticeBaseShape {
    fn lat_construct(&self) -> picogk::Result<picogk::Lattice>;
}

/// Generic “surface point query” interface used across multiple base shapes.
///
/// This mirrors the C# `ISurfaceBaseShape` signature: three ratios are passed
/// and interpreted by each shape according to its own parameterization.
pub trait SurfaceBaseShape {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32>;
}

/// Generic “spine point query” interface used by spine-based base shapes.
pub trait SpineBaseShape {
    fn vec_get_spine_point(&self, ratio: f32) -> Vector3<f32>;
}
