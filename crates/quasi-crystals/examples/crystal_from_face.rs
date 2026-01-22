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
    support::run_viewer_task("crystal_from_face", "crystal_from_face.log", move || {
        use quasi_crystals::aperiodic_tiling::prelude::*;
        use shapekernel::LocalFrame;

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
        let crystal =
            QuasiCrystal::new_from_face(n_generations, initial_face).expect("construct crystal");

        // Step 3: Show last generation
        crystal
            .preview_generation(n_generations - 1, QuasiTilePreviewFace::None)
            .expect("preview generation");
        picogk::Library::log("Finished Task successfully.").expect("log");
    })
}

mod support;
