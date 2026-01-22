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

use crate::{run_viewer_task, RunContext};

pub(super) fn qc_penrose_pattern_showcase(ctx: &RunContext) -> picogk::Result<()> {
    run_viewer_task(
        ctx,
        "penrose_pattern",
        "penrose_pattern_showcase.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::prelude::*;

            // Step 1: Choose number of subdivisions ("generations") between 1 and 10
            let n_generations = 5usize;

            // Step 2: Generate
            let pattern = PenrosePattern::new(n_generations, 20.0);

            // Step 3: Show last generation
            shapekernel::sh::preview_point(
                Vector3::zeros(),
                0.5,
                shapekernel::cp::clr_red(),
                0.9,
                0.4,
                0.7,
            )
            .expect("preview point");
            pattern
                .preview_generation(n_generations - 1)
                .expect("preview generation");
            picogk::Library::log("Finished Task successfully.").expect("log");
        },
    )
}

pub(super) fn qc_introduce_quasi_tiles_task(ctx: &RunContext) -> picogk::Result<()> {
    run_viewer_task(
        ctx,
        "introduce_quasi_tiles",
        "introduce_quasi_tiles.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::prelude::*;

            // Generates the four elementary quasi-tiles consisting of icosahedral faces.
            let face_side = 20.0_f32;

            let frame_01 = LocalFrame::with_position(Vector3::new(100.0, 0.0, 0.0));
            let frame_02 = LocalFrame::with_position(Vector3::new(40.0, 0.0, 0.0));
            let frame_03 = LocalFrame::with_position(Vector3::new(-30.0, 0.0, 0.0));
            let frame_04 = LocalFrame::with_position(Vector3::new(-100.0, 0.0, 0.0));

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

pub(super) fn qc_crystal_from_face_task(ctx: &RunContext) -> picogk::Result<()> {
    run_viewer_task(
        ctx,
        "crystal_from_face",
        "crystal_from_face.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::prelude::*;

            // Step 1: Choose icosahedral face by connector type.
            let initial_face = IcosehedralFace::new(
                LocalFrame::new(),
                IcosehedralFaceDef::Centre,
                IcosehedralFaceType::Line,
                200.0,
            );
            // Alternatives:
            // - IcosehedralFaceType::Triangle
            // - IcosehedralFaceType::Arrow
            initial_face.preview(true).expect("preview initial face");

            // Step 2: Generate (choose 1 or 2, not higher!)
            let n_generations = 2usize;
            let crystal = QuasiCrystal::new_from_face(n_generations, initial_face)
                .expect("construct quasi crystal");

            // Step 3: Show last generation
            crystal
                .preview_generation(n_generations - 1, QuasiTilePreviewFace::None)
                .expect("preview generation");
            picogk::Library::log("Finished Task successfully.").expect("log");
        },
    )
}

pub(super) fn qc_crystal_from_tile_task(ctx: &RunContext) -> picogk::Result<()> {
    run_viewer_task(
        ctx,
        "crystal_from_tile",
        "crystal_from_tile.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::prelude::*;

            // Step 1a: Choose elementary quasi-tile between 1 and 4 as a single list item.
            let initial_tile = quasi_tile_04(LocalFrame::new(), 50.0);
            let initial_tiles = vec![initial_tile];

            // Step 1b: Choose preset, hard-coded list of quasi-tiles.
            // let initial_tiles = QuasiCrystal::first_generation_tiles().expect("preset tiles");

            // Step 2: Generate (choose 1 or 2, not higher!)
            let n_generations = 2usize;
            let crystal = QuasiCrystal::new_from_tiles(n_generations, initial_tiles)
                .expect("construct crystal");

            // Step 3: Show last generation
            crystal
                .preview_generation(n_generations - 1, QuasiTilePreviewFace::Axis)
                .expect("preview generation");
            picogk::Library::log("Finished Task successfully.").expect("log");
        },
    )
}

pub(super) fn qc_wireframe_from_crystal_task(ctx: &RunContext) -> picogk::Result<()> {
    run_viewer_task(
        ctx,
        "wireframe_from_crystal",
        "wireframe_from_crystal.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::prelude::*;

            // Choose 1 or 2, not higher!
            let n_generations = 2usize;

            let initial_tile = quasi_tile_02(LocalFrame::new(), 50.0);
            let crystal = QuasiCrystal::new_from_tiles(n_generations, vec![initial_tile])
                .expect("construct crystal");

            let beam_radius = 1.0_f32;
            let vox = crystal
                .vox_get_wireframe(n_generations - 1, beam_radius)
                .expect("wireframe voxels");
            shapekernel::sh::preview_voxels(vox, shapekernel::cp::clr_blue(), 0.9, 0.4, 0.7)
                .expect("preview voxels");
            picogk::Library::log("Finished Task successfully.").expect("log");
        },
    )
}
