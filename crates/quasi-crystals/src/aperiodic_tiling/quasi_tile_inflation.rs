use nalgebra::Vector3;
use picogk::Vector3Ext;

use shapekernel::utils::vec_operations;
use shapekernel::LocalFrame;

use super::icosehedral_face::{IcosehedralFace, IcosehedralFaceType};
use super::quasi_tile::QuasiTile;
use super::quasi_tile_types::{quasi_tile_01, quasi_tile_03, quasi_tile_04};

/// Inflate / subdivide a single rhombic face into a list of quasi-tiles.
///
/// Ported from `QuasiTileInflation.aGetInflatedFace`.
pub fn inflated_face(face: &IcosehedralFace) -> picogk::Result<Vec<QuasiTile>> {
    let face_normal = face.long_axis.cross(&face.short_axis);
    let frame = LocalFrame::with_zx(face.centre, face_normal, face.long_axis);

    match face.connector {
        IcosehedralFaceType::Line => {
            let mut out = Vec::new();
            out.extend(inflated_black_line(
                face.pt1,
                face.pt2,
                frame.local_z(),
                0.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt1,
                face.pt4,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt3,
                face.pt2,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt3,
                face.pt4,
                frame.local_z(),
                0.0 * std::f32::consts::PI / 5.0,
            )?);
            Ok(out)
        }
        IcosehedralFaceType::Triangle => {
            let mut out = Vec::new();
            out.extend(inflated_purple_line(
                face.pt3,
                face.pt4,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_purple_line(
                face.pt3,
                face.pt2,
                frame.local_z(),
                2.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt1,
                face.pt4,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt1,
                face.pt2,
                frame.local_z(),
                0.0 * std::f32::consts::PI / 5.0,
            )?);
            Ok(out)
        }
        IcosehedralFaceType::Arrow => {
            let mut out = Vec::new();
            out.extend(inflated_purple_line(
                face.pt3,
                face.pt4,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_purple_line(
                face.pt1,
                face.pt4,
                frame.local_z(),
                2.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt3,
                face.pt2,
                frame.local_z(),
                1.0 * std::f32::consts::PI / 5.0,
            )?);
            out.extend(inflated_black_line(
                face.pt1,
                face.pt2,
                frame.local_z(),
                0.0 * std::f32::consts::PI / 5.0,
            )?);
            Ok(out)
        }
    }
}

fn inflated_black_line(
    start: Vector3<f32>,
    end: Vector3<f32>,
    face_normal: Vector3<f32>,
    custom_angle: f32,
) -> picogk::Result<Vec<QuasiTile>> {
    // Target line arrangement
    let target_length = (end - start).norm();
    if target_length <= f32::EPSILON {
        return Ok(Vec::new());
    }
    let target_local_z = (end - start).normalized();
    let target_local_x = face_normal;
    let target_frame = LocalFrame::with_zx(start, target_local_z, target_local_x);

    // Construct sub-tiles (default side = 20, same as upstream)
    let tile_000 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_001 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_002 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_003 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_004 = quasi_tile_01(LocalFrame::new(), 20.0);

    tile_001.attach_to_other_quasi_tile(0, &tile_000, 1, false)?;
    tile_002.attach_to_other_quasi_tile(0, &tile_001, 1, false)?;
    tile_003.attach_to_other_quasi_tile(0, &tile_002, 1, false)?;
    tile_004.attach_to_other_quasi_tile(1, &tile_000, 0, false)?;

    let mut tile_mid = quasi_tile_03(LocalFrame::new(), 20.0);
    tile_mid.attach_to_other_quasi_tile(17, &tile_001, 4, true)?;

    let mut tile_005 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_006 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_007 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_008 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_009 = quasi_tile_01(LocalFrame::new(), 20.0);

    tile_005.attach_to_other_quasi_tile(2, &tile_mid, 0, false)?;
    tile_006.attach_to_other_quasi_tile(2, &tile_mid, 1, false)?;
    tile_007.attach_to_other_quasi_tile(2, &tile_mid, 2, false)?;
    tile_008.attach_to_other_quasi_tile(2, &tile_mid, 3, false)?;
    tile_009.attach_to_other_quasi_tile(2, &tile_mid, 4, false)?;

    let mut tiles = vec![
        tile_000, tile_001, tile_002, tile_003, tile_004, tile_mid, tile_005, tile_006, tile_007,
        tile_008, tile_009,
    ];

    // Current line arrangement (measured from the constructed sub-tiles)
    let s = tiles[0].faces()[2].pt3;
    let e = tiles[10].faces()[4].pt1;
    let current_length = (e - s).norm();
    if current_length <= f32::EPSILON {
        return Ok(Vec::new());
    }

    let current_local_z = (e - s).normalized();

    // Reference-based local X, then custom rotation (matches upstream).
    let mid_last = tiles[5]
        .faces()
        .last()
        .ok_or_else(|| picogk::Error::OperationFailed("Mid tile has no faces".to_string()))?;
    let ref1 = mid_last.pt2;
    let ref2 = mid_last.pt1;
    let cross = current_local_z.cross(&(ref1 - ref2).normalized());
    let mut current_local_x = cross.cross(&current_local_z);
    current_local_x = vec_operations::rotate_around_axis(
        current_local_x,
        custom_angle + std::f32::consts::PI / 10.0,
        current_local_z,
    );
    let current_frame = LocalFrame::with_zx(s, current_local_z, current_local_x);

    let scale = target_length / current_length;
    for tile in &mut tiles {
        tile.apply_trafo(|pt| {
            let rel = vec_operations::express_point_in_frame(&current_frame, pt) * scale;
            vec_operations::translate_point_onto_frame(&target_frame, rel)
        });
    }

    Ok(tiles)
}

fn inflated_purple_line(
    start: Vector3<f32>,
    end: Vector3<f32>,
    face_normal: Vector3<f32>,
    custom_angle: f32,
) -> picogk::Result<Vec<QuasiTile>> {
    // Target line arrangement
    let target_length = (end - start).norm();
    if target_length <= f32::EPSILON {
        return Ok(Vec::new());
    }
    let target_local_z = (end - start).normalized();
    let target_local_x = face_normal;
    let target_frame = LocalFrame::with_zx(start, target_local_z, target_local_x);

    // Construct sub-tiles (default side = 20, same as upstream)
    let tile_000 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_001 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_002 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_003 = quasi_tile_01(LocalFrame::new(), 20.0);
    let mut tile_004 = quasi_tile_01(LocalFrame::new(), 20.0);

    tile_001.attach_to_other_quasi_tile(0, &tile_000, 1, false)?;
    tile_002.attach_to_other_quasi_tile(0, &tile_001, 1, false)?;
    tile_003.attach_to_other_quasi_tile(0, &tile_002, 1, false)?;
    tile_004.attach_to_other_quasi_tile(1, &tile_000, 0, false)?;

    let mut tile_mid = quasi_tile_04(LocalFrame::new(), 20.0);
    tile_mid.attach_to_other_quasi_tile(17, &tile_001, 4, true)?;

    let mut tiles = vec![tile_000, tile_001, tile_002, tile_003, tile_004, tile_mid];

    // Current line arrangement
    let s = tiles[0].faces()[2].pt3;
    let e = tiles[5].faces()[4].pt1;
    let current_length = (e - s).norm();
    if current_length <= f32::EPSILON {
        return Ok(Vec::new());
    }
    let current_local_z = (e - s).normalized();

    let mid_face = tiles[5].faces().get(2).ok_or_else(|| {
        picogk::Error::OperationFailed("Mid tile does not have face[2]".to_string())
    })?;
    let ref1 = mid_face.pt2;
    let ref2 = mid_face.pt1;
    let cross = current_local_z.cross(&(ref1 - ref2).normalized());
    let mut current_local_x = cross.cross(&current_local_z);
    current_local_x = vec_operations::rotate_around_axis(
        current_local_x,
        custom_angle + std::f32::consts::PI / 10.0,
        current_local_z,
    );
    let current_frame = LocalFrame::with_zx(s, current_local_z, current_local_x);

    let scale = target_length / current_length;
    for tile in &mut tiles {
        tile.apply_trafo(|pt| {
            let rel = vec_operations::express_point_in_frame(&current_frame, pt) * scale;
            vec_operations::translate_point_onto_frame(&target_frame, rel)
        });
    }

    Ok(tiles)
}
