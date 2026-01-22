// SPDX-License-Identifier: CC0-1.0
//
// This example code file is released to the public under Creative Commons CC0.
// See https://creativecommons.org/publicdomain/zero/1.0/legalcode
//
// To the extent possible under law, LEAP 71 has waived all copyright and
// related or neighboring rights to this example code.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
// OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.

fn main() -> picogk::Result<()> {
    support::run_viewer_task(
        "introduce_quasi_tiles",
        "introduce_quasi_tiles.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::LocalFrame;

            let face_side = 20.0_f32;

            let frame_01 = LocalFrame::with_position(nalgebra::Vector3::new(100.0, 0.0, 0.0));
            let frame_02 = LocalFrame::with_position(nalgebra::Vector3::new(40.0, 0.0, 0.0));
            let frame_03 = LocalFrame::with_position(nalgebra::Vector3::new(-30.0, 0.0, 0.0));
            let frame_04 = LocalFrame::with_position(nalgebra::Vector3::new(-100.0, 0.0, 0.0));

            let tile_01 = quasi_tile_01(frame_01, face_side);
            let tile_02 = quasi_tile_02(frame_02, face_side);
            let tile_03 = quasi_tile_03(frame_03, face_side);
            let tile_04 = quasi_tile_04(frame_04, face_side);

            tile_01
                .preview(QuasiTilePreviewFace::Connector)
                .expect("preview tile 01");
            tile_02
                .preview(QuasiTilePreviewFace::Connector)
                .expect("preview tile 02");
            tile_03
                .preview(QuasiTilePreviewFace::Connector)
                .expect("preview tile 03");
            tile_04
                .preview(QuasiTilePreviewFace::Connector)
                .expect("preview tile 04");
            picogk::Library::log("Finished Task successfully.").expect("log");
        },
    )
}

mod support;
