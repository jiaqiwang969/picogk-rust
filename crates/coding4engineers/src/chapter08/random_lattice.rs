// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_08/chapter_08.cs` (App.Run).

use nalgebra::Vector3;
use picogk::{Lattice, Result, Voxels};
use std::cell::Cell;

pub struct RandomLatticeScene {
    pub voxels: Voxels,
    pub steps: usize,
    pub seed: u32,
}

/// Deterministic pseudo-random generator (LCG).
///
/// We keep the tutorial port self-contained and stable across platforms/tests.
struct LcgRng {
    state: Cell<u32>,
}

impl LcgRng {
    fn new(seed: u32) -> Self {
        Self {
            state: Cell::new(seed),
        }
    }

    fn next_u32(&self) -> u32 {
        let s = self
            .state
            .get()
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        self.state.set(s);
        s
    }

    fn next_f32_01(&self) -> f32 {
        // Keep only 24 bits for stable float mapping.
        let v = (self.next_u32() >> 8) as f32 / ((u32::MAX >> 8) as f32);
        v.clamp(0.0, 1.0)
    }
}

/// Build the Chapter 08 demo:
/// - random beam walk (as a lattice),
/// - intersect with a sphere lattice,
/// - return the resulting voxels.
pub fn build_chapter_08_random_lattice(seed: u32, steps: usize) -> Result<RandomLatticeScene> {
    let mut lat = Lattice::new()?;
    let mut prev = Vector3::zeros();
    let rng = LcgRng::new(seed);

    for _ in 0..steps {
        let next = Vector3::new(
            rng.next_f32_01() * 100.0,
            rng.next_f32_01() * 100.0,
            rng.next_f32_01() * 100.0,
        );

        // C# uses `AddBeam(..., 1, 1, true)`. In PicoGK Rust `add_beam` defaults to round-cap.
        lat.add_beam(prev, next, 1.0, 1.0);
        prev = next;
    }

    let mut vox_lat = Voxels::from_lattice(&lat)?;

    let mut lat_sphere = Lattice::new()?;
    lat_sphere.add_sphere(Vector3::new(50.0, 50.0, 50.0), 40.0);
    let vox_sphere = Voxels::from_lattice(&lat_sphere)?;

    vox_lat.bool_intersect(&vox_sphere);

    Ok(RandomLatticeScene {
        voxels: vox_lat,
        steps,
        seed,
    })
}
