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

use nalgebra::Vector3;

fn main() -> picogk::Result<()> {
    support::run_viewer_task(
        "penrose_pattern",
        "penrose_pattern_showcase.log",
        move || {
            use quasi_crystals::aperiodic_tiling::prelude::*;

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

mod support;
