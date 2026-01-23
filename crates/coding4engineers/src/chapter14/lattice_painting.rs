// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs` (LatticePainting.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{Lattice, Library, Result, Voxels};

/// Port of `LatticePainting.Run()`:
/// - "paint" a curve by dropping spheres into a lattice
/// - voxelize the lattice
pub fn build_lattice_painting() -> Result<Voxels> {
    let mut lat = Lattice::new()?;

    let mut pos = Vector3::zeros();
    let mut f: f32 = 0.0;
    while f < std::f32::consts::PI * 4.0 {
        pos.x += Library::voxel_size_mm();
        pos.y = f.sin() * 20.0;
        pos.z = f.cos() * 50.0;
        lat.add_sphere(pos, 5.0);
        f += 0.01;
    }

    Voxels::from_lattice(&lat)
}
