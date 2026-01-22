use picogk::Vector3Ext;

use shapekernel::utils::vec_operations;
use shapekernel::LocalFrame;

use super::icosehedral_face::{IcosehedralFace, IcosehedralFaceDef, IcosehedralFaceType};
use super::quasi_tile::QuasiTile;

/// Port of `QuasiTile_01`.
pub fn quasi_tile_01(frame0c: LocalFrame, face_side: f32) -> QuasiTile {
    let clr = shapekernel::cp::clr_red();

    let rot_angle = (360.0 / 3.0_f32).to_radians();

    let ref_face = IcosehedralFace::new(
        frame0c,
        IcosehedralFaceDef::LongAxis,
        IcosehedralFaceType::Line,
        face_side,
    );
    let long_axis = (ref_face.pt3 - ref_face.pt1).norm();
    let short_axis = (ref_face.pt4 - ref_face.pt2).norm();
    let dome_triangle_side = short_axis;
    let dome_triangle_height = dome_triangle_side / (2.0 * 3.0_f32.sqrt());
    let tilt_angle_rad = (dome_triangle_height / (0.5 * long_axis)).asin();
    let tilt_angle_deg = 90.0 - tilt_angle_rad.to_degrees();
    let tilt_angle = (-tilt_angle_deg).to_radians();

    // lower dome centre faces
    let mut lower_centre_faces: Vec<IcosehedralFace> = Vec::with_capacity(3);
    for i in 0..3 {
        let mut frame1b = frame0c.rotate((i as f32) * rot_angle, frame0c.local_z());
        frame1b = frame1b.rotate(tilt_angle, frame1b.local_y());

        lower_centre_faces.push(IcosehedralFace::new(
            frame1b,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Triangle,
            face_side,
        ));
    }

    // mirror upper dome
    let lower_z = vec_operations::express_point_in_frame(&frame0c, lower_centre_faces[0].pt2).z;
    let upper_z = vec_operations::express_point_in_frame(&frame0c, lower_centre_faces[0].pt3).z;
    let max_z = lower_z + upper_z;
    let frame1c = frame0c
        .translate(max_z * frame0c.local_z())
        .invert(true, true);

    // upper dome centre faces
    let mut upper_centre_faces: Vec<IcosehedralFace> = Vec::with_capacity(3);
    for i in 0..3 {
        let mut frame1t = frame1c.rotate((i as f32) * rot_angle, frame1c.local_z());
        frame1t = frame1t.rotate(tilt_angle, frame1t.local_y());

        upper_centre_faces.push(IcosehedralFace::new(
            frame1t,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // flip lower faces (matches upstream; leaves axis fields untouched)
    for face in &mut lower_centre_faces {
        face.flip_around_short_axis();
        face.flip_around_long_axis();
    }

    let mut faces = Vec::with_capacity(lower_centre_faces.len() + upper_centre_faces.len());
    faces.extend(lower_centre_faces);
    faces.extend(upper_centre_faces);
    QuasiTile::new(clr, faces)
}

/// Port of `QuasiTile_02`.
pub fn quasi_tile_02(frame0c: LocalFrame, face_side: f32) -> QuasiTile {
    let clr = shapekernel::cp::clr_lemongrass();

    let ref_face = IcosehedralFace::new(
        frame0c,
        IcosehedralFaceDef::LongAxis,
        IcosehedralFaceType::Line,
        face_side,
    );
    let long_axis = (ref_face.pt3 - ref_face.pt1).norm();

    let frame1b = frame0c;
    let frame1t = frame0c
        .translate(long_axis * frame0c.local_z())
        .invert(true, true);

    let face1b = IcosehedralFace::new(
        frame1b,
        IcosehedralFaceDef::Centre,
        IcosehedralFaceType::Line,
        face_side,
    );
    let face1t = IcosehedralFace::new(
        frame1t,
        IcosehedralFaceDef::Centre,
        IcosehedralFaceType::Line,
        face_side,
    );

    let mut side_faces: Vec<IcosehedralFace> = Vec::new();
    let mut angled_faces: Vec<IcosehedralFace> = Vec::new();

    // Side #1 (pt2)
    {
        let side1b = face1b.pt2;
        let side1t = face1t.pt2;
        let long1s = (side1t - side1b).normalized();
        let short1s = (face1b.pt3 - face1b.pt1).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(side1b, normal1s, long1s);
        let face1s = IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Triangle,
            face_side,
        );
        side_faces.push(face1s);

        // Angled faces on the bottom
        {
            let centre2s = 0.5 * (face1b.pt1 + face1s.pt2);
            let long2s = (centre2s - side1b).normalized();
            let short2s = (centre2s - face1b.pt1).normalized();
            let normal2s = long2s.cross(&short2s);
            let frame2s = LocalFrame::with_zx(side1b, normal2s, long2s);
            let face2s = IcosehedralFace::new(
                frame2s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Arrow,
                face_side,
            );

            let centre3s = 0.5 * (face1b.pt3 + face1s.pt4);
            let long3s = (centre3s - side1b).normalized();
            let short3s = (centre3s - face1b.pt3).normalized();
            let normal3s = long3s.cross(&short3s);
            let frame3s = LocalFrame::with_zx(side1b, normal3s, long3s);
            let face3s = IcosehedralFace::new(
                frame3s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Arrow,
                face_side,
            );

            angled_faces.push(face2s);
            angled_faces.push(face3s);
        }
        // Angled faces on the top
        {
            let centre2s = 0.5 * (face1t.pt1 + face1s.pt4);
            let long2s = (centre2s - side1t).normalized();
            let short2s = (centre2s - face1t.pt1).normalized();
            let normal2s = long2s.cross(&short2s);
            let frame2s = LocalFrame::with_zx(side1t, normal2s, long2s);
            let face2s = IcosehedralFace::new(
                frame2s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Triangle,
                face_side,
            );

            let centre3s = 0.5 * (face1t.pt3 + face1s.pt2);
            let long3s = (centre3s - side1t).normalized();
            let short3s = (centre3s - face1t.pt3).normalized();
            let normal3s = long3s.cross(&short3s);
            let frame3s = LocalFrame::with_zx(side1t, normal3s, long3s);
            let face3s = IcosehedralFace::new(
                frame3s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Triangle,
                face_side,
            );

            angled_faces.push(face2s);
            angled_faces.push(face3s);
        }
    }

    // Side #2 (pt4)
    {
        let side1b = face1b.pt4;
        let side1t = face1t.pt4;
        let long1s = (side1t - side1b).normalized();
        let short1s = (face1b.pt3 - face1b.pt1).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(side1b, normal1s, long1s);
        let face1s = IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Triangle,
            face_side,
        );
        side_faces.push(face1s);

        // Angled faces on the bottom
        {
            let centre2s = 0.5 * (face1b.pt1 + face1s.pt2);
            let long2s = (centre2s - side1b).normalized();
            let short2s = (centre2s - face1b.pt1).normalized();
            let normal2s = long2s.cross(&short2s);
            let frame2s = LocalFrame::with_zx(side1b, normal2s, long2s);
            let face2s = IcosehedralFace::new(
                frame2s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Arrow,
                face_side,
            );

            let centre3s = 0.5 * (face1b.pt3 + face1s.pt4);
            let long3s = (centre3s - side1b).normalized();
            let short3s = (centre3s - face1b.pt3).normalized();
            let normal3s = long3s.cross(&short3s);
            let frame3s = LocalFrame::with_zx(side1b, normal3s, long3s);
            let face3s = IcosehedralFace::new(
                frame3s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Arrow,
                face_side,
            );

            angled_faces.push(face2s);
            angled_faces.push(face3s);
        }
        // Angled faces on the top
        {
            let centre2s = 0.5 * (face1t.pt1 + face1s.pt4);
            let long2s = (centre2s - side1t).normalized();
            let short2s = (centre2s - face1t.pt1).normalized();
            let normal2s = long2s.cross(&short2s);
            let frame2s = LocalFrame::with_zx(side1t, normal2s, long2s);
            let face2s = IcosehedralFace::new(
                frame2s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Triangle,
                face_side,
            );

            let centre3s = 0.5 * (face1t.pt3 + face1s.pt2);
            let long3s = (centre3s - side1t).normalized();
            let short3s = (centre3s - face1t.pt3).normalized();
            let normal3s = long3s.cross(&short3s);
            let frame3s = LocalFrame::with_zx(side1t, normal3s, long3s);
            let face3s = IcosehedralFace::new(
                frame3s,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Triangle,
                face_side,
            );

            angled_faces.push(face2s);
            angled_faces.push(face3s);
        }
    }

    // flip side faces
    for face in &mut side_faces {
        face.flip_around_short_axis();
        face.flip_around_long_axis();
    }

    let mut faces = Vec::with_capacity(2 + side_faces.len() + angled_faces.len());
    faces.push(face1b);
    faces.push(face1t);
    faces.extend(side_faces);
    faces.extend(angled_faces);

    QuasiTile::new(clr, faces)
}

/// Port of `QuasiTile_03`.
pub fn quasi_tile_03(frame0c: LocalFrame, face_side: f32) -> QuasiTile {
    let clr = shapekernel::cp::clr_crystal();

    let rot_angle = (360.0 / 5.0_f32).to_radians();

    let ref_face = IcosehedralFace::new(
        frame0c,
        IcosehedralFaceDef::LongAxis,
        IcosehedralFaceType::Line,
        face_side,
    );
    let long_axis = (ref_face.pt3 - ref_face.pt1).norm();
    let short_axis = (ref_face.pt4 - ref_face.pt2).norm();

    let dome_pentagon_side = short_axis;
    let dome_pentagon_height = dome_pentagon_side / (2.0 * (5.0 - 20.0_f32.sqrt()).sqrt());
    let tilt_angle_rad = (dome_pentagon_height / (0.5 * long_axis)).asin();
    let tilt_angle_deg = 90.0 - tilt_angle_rad.to_degrees();
    let tilt_angle = (-tilt_angle_deg).to_radians();

    // lower centre faces
    let mut lower_centre: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let mut frame1b = frame0c.rotate((i as f32) * rot_angle, frame0c.local_z());
        frame1b = frame1b.rotate(tilt_angle, frame1b.local_y());
        lower_centre.push(IcosehedralFace::new(
            frame1b,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Triangle,
            face_side,
        ));
    }

    // lower side faces
    let mut lower_side: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let lower_index = if i == 0 { 4 } else { i - 1 };
        let upper_index = i;

        let face1b = lower_centre[lower_index];
        let face2b = lower_centre[upper_index];

        let tip1b = face1b.pt3;
        let tip2b = face2b.pt3;
        let long1s = (tip2b - tip1b).normalized();
        let centre1s = tip1b + 0.5 * (tip2b - tip1b);
        let short1s = (face1b.pt4 - centre1s).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(tip1b, normal1s, long1s);

        lower_side.push(IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Arrow,
            face_side,
        ));
    }

    // mirror upper dome
    let lower_z = vec_operations::express_point_in_frame(&frame0c, lower_side[0].pt1).z;
    let upper_z = vec_operations::express_point_in_frame(&frame0c, lower_side[0].pt2).z;
    let max_z = lower_z + upper_z;
    let frame1c = frame0c
        .translate(max_z * frame0c.local_z())
        .invert(true, true);

    // upper centre faces
    let mut upper_centre: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let mut frame1t = frame1c.rotate((i as f32) * rot_angle, frame1c.local_z());
        frame1t = frame1t.rotate(tilt_angle, frame1t.local_y());

        upper_centre.push(IcosehedralFace::new(
            frame1t,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // upper side faces
    let mut upper_side: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let lower_index = if i == 0 { 4 } else { i - 1 };
        let upper_index = i;

        let face1b = upper_centre[lower_index];
        let face2b = upper_centre[upper_index];

        let tip1b = face1b.pt3;
        let tip2b = face2b.pt3;
        let long1s = (tip2b - tip1b).normalized();
        let centre1s = tip1b + 0.5 * (tip2b - tip1b);
        let short1s = (face1b.pt4 - centre1s).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(tip1b, normal1s, long1s);

        upper_side.push(IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    let mut faces = Vec::with_capacity(
        lower_centre.len() + lower_side.len() + upper_side.len() + upper_centre.len(),
    );
    faces.extend(lower_centre);
    faces.extend(lower_side);
    faces.extend(upper_side);
    faces.extend(upper_centre);

    QuasiTile::new(clr, faces)
}

/// Port of `QuasiTile_04`.
pub fn quasi_tile_04(frame0c: LocalFrame, face_side: f32) -> QuasiTile {
    let clr = shapekernel::cp::clr_blueberry();

    let rot_angle = (360.0 / 5.0_f32).to_radians();

    let ref_face = IcosehedralFace::new(
        frame0c,
        IcosehedralFaceDef::LongAxis,
        IcosehedralFaceType::Line,
        face_side,
    );
    let long_axis = (ref_face.pt3 - ref_face.pt1).norm();
    let short_axis = (ref_face.pt4 - ref_face.pt2).norm();
    let tile_side = (ref_face.pt2 - ref_face.pt1).norm();

    let dome_pentagon_side = short_axis;
    let dome_pentagon_height = dome_pentagon_side / (2.0 * (5.0 - 20.0_f32.sqrt()).sqrt());
    let tilt_angle_rad = (dome_pentagon_height / (0.5 * long_axis)).asin();
    let tilt_angle_deg = 90.0 - tilt_angle_rad.to_degrees();
    let tilt_angle = (-tilt_angle_deg).to_radians();

    // lower centre faces
    let mut lower_centre: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let mut frame1b = frame0c.rotate((i as f32) * rot_angle, frame0c.local_z());
        frame1b = frame1b.rotate(tilt_angle, frame1b.local_y());
        lower_centre.push(IcosehedralFace::new(
            frame1b,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // lower side faces
    let mut lower_side: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let lower_index = if i == 0 { 4 } else { i - 1 };
        let upper_index = i;

        let face1b = lower_centre[lower_index];
        let face2b = lower_centre[upper_index];

        let tip1b = face1b.pt3;
        let tip2b = face2b.pt3;
        let long1s = (tip2b - tip1b).normalized();
        let centre1s = tip1b + 0.5 * (tip2b - tip1b);
        let short1s = (face1b.pt4 - centre1s).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(tip1b, normal1s, long1s);

        lower_side.push(IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // mirror upper dome
    let lower_z = vec_operations::express_point_in_frame(&frame0c, lower_side[0].pt1).z;
    let upper_z = vec_operations::express_point_in_frame(&frame0c, lower_side[0].pt2).z;
    let max_z = lower_z + upper_z + tile_side;
    let frame1c = frame0c
        .translate(max_z * frame0c.local_z())
        .invert(true, true);

    // upper centre faces
    let mut upper_centre: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let mut frame1t = frame1c.rotate((i as f32) * rot_angle, frame1c.local_z());
        frame1t = frame1t.rotate(tilt_angle, frame1t.local_y());

        upper_centre.push(IcosehedralFace::new(
            frame1t,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // upper side faces
    let mut upper_side: Vec<IcosehedralFace> = Vec::with_capacity(5);
    for i in 0..5 {
        let lower_index = if i == 0 { 4 } else { i - 1 };
        let upper_index = i;

        let face1b = upper_centre[lower_index];
        let face2b = upper_centre[upper_index];

        let tip1b = face1b.pt3;
        let tip2b = face2b.pt3;
        let long1s = (tip2b - tip1b).normalized();
        let centre1s = tip1b + 0.5 * (tip2b - tip1b);
        let short1s = (face1b.pt4 - centre1s).normalized();
        let normal1s = long1s.cross(&short1s);
        let frame1s = LocalFrame::with_zx(tip1b, normal1s, long1s);

        upper_side.push(IcosehedralFace::new(
            frame1s,
            IcosehedralFaceDef::LongAxis,
            IcosehedralFaceType::Line,
            face_side,
        ));
    }

    // middle faces
    let mut middle: Vec<IcosehedralFace> = Vec::with_capacity(10);
    for i in 0..5 {
        // middle face #1
        {
            let face_u = upper_side[i];
            let face_l = lower_side[4 - i];
            let long1m = (face_u.pt1 - face_l.pt1).normalized();
            let short1m = (face_u.pt2 - face_l.pt2).normalized();
            let normal1m = short1m.cross(&long1m);
            let frame1m = LocalFrame::with_zx(face_l.pt1, normal1m, long1m);
            middle.push(IcosehedralFace::new(
                frame1m,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Line,
                face_side,
            ));
        }
        // middle face #2
        {
            let upper_index = (i + 1) % 5;
            let face1u = upper_side[upper_index];
            let face1l = lower_side[4 - i];
            let long1m = (face1u.pt1 - face1l.pt1).normalized();

            let lower_index = (3 + 5 - i) % 5;
            let face2u = upper_side[i];
            let face2l = lower_side[lower_index];
            let short1m = (face2u.pt2 - face2l.pt2).normalized();
            let normal1m = short1m.cross(&long1m);
            let frame1m = LocalFrame::with_zx(face1l.pt1, normal1m, long1m);
            middle.push(IcosehedralFace::new(
                frame1m,
                IcosehedralFaceDef::LongAxis,
                IcosehedralFaceType::Line,
                face_side,
            ));
        }
    }

    let mut faces = Vec::with_capacity(
        lower_centre.len()
            + lower_side.len()
            + upper_side.len()
            + upper_centre.len()
            + middle.len(),
    );
    faces.extend(lower_centre);
    faces.extend(lower_side);
    faces.extend(upper_side);
    faces.extend(upper_centre);
    faces.extend(middle);

    QuasiTile::new(clr, faces)
}
