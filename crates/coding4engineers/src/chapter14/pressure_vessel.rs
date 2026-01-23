// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs` (PressureVessel.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{BBox3, Lattice, Result, Voxels};

pub struct PressureVesselParts {
    pub vox_fluid_volume: Voxels,
    pub vox_vessel: Voxels,
}

/// Port of `PressureVessel.Run()`:
/// - build a fluid volume (vessel + pipe) using lattices
/// - convert it to a pressure vessel shell (offset - original)
/// - crop/trim the result to open one end
pub fn build_pressure_vessel() -> Result<PressureVesselParts> {
    let mut lat_vessel_volume = Lattice::new()?;
    lat_vessel_volume.add_beam(Vector3::zeros(), Vector3::new(100.0, 0.0, 0.0), 20.0, 20.0);

    let mut lat_pipe_volume = Lattice::new()?;
    // The C# example disables round-caps for this beam.
    lat_pipe_volume.add_beam_with_cap(
        Vector3::zeros(),
        Vector3::new(-51.0, 0.0, 0.0),
        10.0,
        10.0,
        false,
    );

    let vox_vessel_volume = Voxels::from_lattice(&lat_vessel_volume)?;
    let vox_pipe_volume = Voxels::from_lattice(&lat_pipe_volume)?;

    let mut vox_fluid_volume = vox_vessel_volume.try_clone()?;
    vox_fluid_volume.bool_add(&vox_pipe_volume);

    // Shell = offset(fluid) - fluid
    let vox_shell_outside = vox_fluid_volume.vox_offset(2.0)?;
    let mut vox_vessel = vox_shell_outside.try_clone()?;
    vox_vessel.bool_subtract(&vox_fluid_volume);

    // Crop: extend min.x to open one side.
    let mut bbox = vox_vessel.bounding_box();
    let mut min = bbox.min();
    min.x = -50.0;
    bbox = BBox3::new(min, bbox.max());
    vox_vessel.trim(bbox)?;

    Ok(PressureVesselParts {
        vox_fluid_volume,
        vox_vessel,
    })
}
