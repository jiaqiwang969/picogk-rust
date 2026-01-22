use nalgebra::Vector3;
use picogk::{ColorFloat, Vector3Ext};

use shapekernel::utils::{mesh_utility, vec_operations};
use shapekernel::LocalFrame;

use super::icosehedral_face::{IcosehedralFace, IcosehedralFaceType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuasiTilePreviewFace {
    None,
    Axis,
    Connector,
}

/// Base quasi-tile: a colored collection of rhombic faces with attachment helpers.
#[derive(Debug, Clone)]
pub struct QuasiTile {
    clr: ColorFloat,
    faces: Vec<IcosehedralFace>,
}

impl QuasiTile {
    pub fn new(clr: ColorFloat, faces: Vec<IcosehedralFace>) -> Self {
        Self { clr, faces }
    }

    pub fn faces(&self) -> &[IcosehedralFace] {
        &self.faces
    }

    pub fn faces_mut(&mut self) -> &mut [IcosehedralFace] {
        &mut self.faces
    }

    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// Apply a vertex-wise coordinate transformation to all faces of the tile.
    pub fn apply_trafo<F>(&mut self, trafo: F)
    where
        F: Fn(Vector3<f32>) -> Vector3<f32>,
    {
        for face in &mut self.faces {
            face.pt1 = trafo(face.pt1);
            face.pt2 = trafo(face.pt2);
            face.pt3 = trafo(face.pt3);
            face.pt4 = trafo(face.pt4);

            face.centre = face.pt1 + 0.5 * (face.pt3 - face.pt1);
            face.long_axis = (face.pt3 - face.pt1).normalized();
            face.short_axis = (face.pt4 - face.pt2).normalized();
        }
    }

    /// Compute the tile centre from all unique vertices (rounded to 4 digits).
    pub fn rounded_centre(&self) -> Vector3<f32> {
        use std::collections::HashSet;
        let mut unique: HashSet<[i32; 3]> = HashSet::new();
        let mut sum = Vector3::zeros();
        let mut n = 0usize;

        let scale = 10_000.0_f32;
        for face in &self.faces {
            for v in [face.pt1, face.pt2, face.pt3, face.pt4] {
                let key = [
                    (v.x * scale).round() as i32,
                    (v.y * scale).round() as i32,
                    (v.z * scale).round() as i32,
                ];
                if unique.insert(key) {
                    sum += Vector3::new(
                        key[0] as f32 / scale,
                        key[1] as f32 / scale,
                        key[2] as f32 / scale,
                    );
                    n += 1;
                }
            }
        }

        if n == 0 {
            return Vector3::zeros();
        }
        let centre = sum / (n as f32);
        Vector3::new(
            (centre.x * scale).round() / scale,
            (centre.y * scale).round() / scale,
            (centre.z * scale).round() / scale,
        )
    }

    /// Visualize the tile as a mesh, with optional per-face previews.
    pub fn preview(&self, face_preview: QuasiTilePreviewFace) -> picogk::Result<()> {
        let mut mesh = picogk::Mesh::new()?;
        let centre = self.rounded_centre();

        for face in &self.faces {
            let normal = (face.pt3 - face.pt1)
                .normalized()
                .cross(&(face.pt4 - face.pt2).normalized());

            if vec_operations::check_alignment(normal, face.centre - centre) {
                mesh_utility::add_quad(&mut mesh, face.pt1, face.pt2, face.pt3, face.pt4);
            } else {
                mesh_utility::add_quad(&mut mesh, face.pt1, face.pt4, face.pt3, face.pt2);
            }

            match face_preview {
                QuasiTilePreviewFace::Axis => face.preview(false)?,
                QuasiTilePreviewFace::Connector => face.preview(true)?,
                QuasiTilePreviewFace::None => {}
            }
        }

        let _ = shapekernel::sh::preview_mesh(mesh, self.clr, 0.9, 0.4, 0.7)?;
        Ok(())
    }

    /// Return a connector frame sitting on the centre of the specified face.
    pub fn connector_frame(&self, face_index: usize, index: usize) -> picogk::Result<LocalFrame> {
        let face = self
            .faces
            .get(face_index)
            .ok_or_else(|| picogk::Error::OperationFailed("Face index out of range".to_string()))?;

        let pos = face.centre;
        let mut local_x = (face.pt3 - face.pt1).normalized();
        let local_y = (face.pt4 - face.pt2).normalized();
        let local_z = local_x.cross(&local_y);
        let local_z = vec_operations::flip_for_alignment(local_z, pos - self.rounded_centre());

        if index != 0 && face.connector == IcosehedralFaceType::Line {
            local_x *= -1.0;
        }

        Ok(LocalFrame::with_zx(pos, local_z, local_x))
    }

    /// Rotate and position this tile so that `this_face_index` attaches onto `other_face_index`.
    pub fn attach_to_other_quasi_tile(
        &mut self,
        this_face_index: usize,
        other: &QuasiTile,
        other_face_index: usize,
        switch: bool,
    ) -> picogk::Result<()> {
        let this_face = self.faces.get(this_face_index).ok_or_else(|| {
            picogk::Error::OperationFailed(
                "This face index exceeds number of faces on this quasi tile".to_string(),
            )
        })?;
        let other_face = other.faces.get(other_face_index).ok_or_else(|| {
            picogk::Error::OperationFailed(
                "Other face index exceeds number of faces on other quasi tile".to_string(),
            )
        })?;

        if this_face.connector != other_face.connector {
            return Err(picogk::Error::OperationFailed(
                "Connector types do not match".to_string(),
            ));
        }

        let other_index = if switch { 1 } else { 0 };
        let other_connector = other.connector_frame(other_face_index, other_index)?;
        let this_current = self
            .connector_frame(this_face_index, 0)?
            .invert(true, false);

        for face in &mut self.faces {
            face.pt1 = vec_operations::express_point_in_frame(&this_current, face.pt1);
            face.pt2 = vec_operations::express_point_in_frame(&this_current, face.pt2);
            face.pt3 = vec_operations::express_point_in_frame(&this_current, face.pt3);
            face.pt4 = vec_operations::express_point_in_frame(&this_current, face.pt4);

            face.pt1 = vec_operations::translate_point_onto_frame(&other_connector, face.pt1);
            face.pt2 = vec_operations::translate_point_onto_frame(&other_connector, face.pt2);
            face.pt3 = vec_operations::translate_point_onto_frame(&other_connector, face.pt3);
            face.pt4 = vec_operations::translate_point_onto_frame(&other_connector, face.pt4);

            face.centre = face.pt1 + 0.5 * (face.pt3 - face.pt1);
            face.long_axis = (face.pt3 - face.pt1).normalized();
            face.short_axis = (face.pt4 - face.pt2).normalized();
        }

        Ok(())
    }
}
