use crate::base_shape::BaseShape;
use crate::base_shapes::{BaseCone, BaseCylinder, BasePipe};
use crate::frames::LocalFrame;
use nalgebra::Vector3;

/// Simplified cylinder/cone/pipe constructors (ported from C# `CylUtility`).
pub struct CylUtility;

impl CylUtility {
    /// Create a base cylinder along the absolute Z axis.
    pub fn vox_get_cyl(start_z: f32, end_z: f32, radius: f32) -> picogk::Result<picogk::Voxels> {
        let frame = LocalFrame::with_position(Vector3::new(0.0, 0.0, start_z));
        let length = end_z - start_z;
        BaseCylinder::new(frame, length, radius).vox_construct()
    }

    /// Create a base cone along the absolute Z axis.
    pub fn vox_get_cone(
        start_z: f32,
        end_z: f32,
        start_radius: f32,
        end_radius: f32,
    ) -> picogk::Result<picogk::Voxels> {
        let frame = LocalFrame::with_position(Vector3::new(0.0, 0.0, start_z));
        let length = end_z - start_z;
        BaseCone::new(frame, length, start_radius, end_radius).vox_construct()
    }

    /// Create a base pipe along the absolute Z axis.
    pub fn vox_get_pipe(
        start_z: f32,
        end_z: f32,
        inner_radius: f32,
        outer_radius: f32,
    ) -> picogk::Result<picogk::Voxels> {
        let frame = LocalFrame::with_position(Vector3::new(0.0, 0.0, start_z));
        let length = end_z - start_z;
        BasePipe::new(frame, length, inner_radius, outer_radius).vox_construct()
    }

    /// Create a base cylinder along the reference frame's local Z axis.
    pub fn vox_get_cyl_in_frame(
        ref_frame: LocalFrame,
        start_z: f32,
        end_z: f32,
        radius: f32,
    ) -> picogk::Result<picogk::Voxels> {
        let frame = ref_frame.translate(start_z * ref_frame.local_z());
        let length = end_z - start_z;
        BaseCylinder::new(frame, length, radius).vox_construct()
    }

    /// Create a base cone along the reference frame's local Z axis.
    pub fn vox_get_cone_in_frame(
        ref_frame: LocalFrame,
        start_z: f32,
        end_z: f32,
        start_radius: f32,
        end_radius: f32,
    ) -> picogk::Result<picogk::Voxels> {
        let frame = ref_frame.translate(start_z * ref_frame.local_z());
        let length = end_z - start_z;
        BaseCone::new(frame, length, start_radius, end_radius).vox_construct()
    }

    /// Create a base pipe along the reference frame's local Z axis.
    pub fn vox_get_pipe_in_frame(
        ref_frame: LocalFrame,
        start_z: f32,
        end_z: f32,
        inner_radius: f32,
        outer_radius: f32,
    ) -> picogk::Result<picogk::Voxels> {
        let frame = ref_frame.translate(start_z * ref_frame.local_z());
        let length = end_z - start_z;
        BasePipe::new(frame, length, inner_radius, outer_radius).vox_construct()
    }
}
