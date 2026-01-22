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
        "wireframe_from_crystal",
        "wireframe_from_crystal.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;
            use shapekernel::LocalFrame;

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

mod support;
