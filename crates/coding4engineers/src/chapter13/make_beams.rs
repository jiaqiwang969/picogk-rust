// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_13/chapter_13.cs`
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{BBox3, Lattice, Result, Voxels};

pub struct BeamPipe {
    pub vox_inside: Voxels,
    pub vox_outside: Voxels,
    pub vox_pipe: Voxels,
}

/// Port of `MakeBeams.Run()`:
/// - create a lattice of beams
/// - voxelize it
/// - create a "pipe" by subtracting an offset from the original
/// - crop it to a bounding box
pub fn build_beam_pipe() -> Result<BeamPipe> {
    let mut lat = Lattice::new()?;

    lat.add_beam(Vector3::zeros(), Vector3::new(100.0, 0.0, 0.0), 10.0, 10.0);
    lat.add_beam(
        Vector3::new(100.0, 0.0, 0.0),
        Vector3::new(100.0, 100.0, 0.0),
        10.0,
        10.0,
    );
    lat.add_beam(
        Vector3::new(100.0, 100.0, 0.0),
        Vector3::new(100.0, 100.0, 100.0),
        10.0,
        10.0,
    );

    let bbox = BBox3::new(
        Vector3::new(0.0, -12.0, -12.0),
        Vector3::new(112.0, 112.0, 100.0),
    );

    let vox_inside = Voxels::from_lattice(&lat)?;
    let vox_outside = vox_inside.vox_offset(2.0)?;

    let mut vox_pipe = vox_outside.try_clone()?;
    vox_pipe.bool_subtract(&vox_inside);
    vox_pipe.trim(bbox)?;

    Ok(BeamPipe {
        vox_inside,
        vox_outside,
        vox_pipe,
    })
}
