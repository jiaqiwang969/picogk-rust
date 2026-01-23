// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_14/chapter_14.cs` (Manifold.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Vector3;
use picogk::{BBox3, Lattice, Mesh, Result, Voxels};

pub struct ManifoldParts {
    pub vox_fluid_volume: Voxels,
    pub vox_vessel: Voxels,
}

/// Port of `Manifold.Run()`:
/// - build a "fluid volume" using beams
/// - offset the fluid volume to create an outer shell
/// - fill gaps by projecting Z slices downward
/// - add a flange
/// - subtract the fluid volume to create piping
/// - trim to open the ends
pub fn build_manifold() -> Result<ManifoldParts> {
    // Outflow pipe.
    let mut lat_outflow_volume = Lattice::new()?;
    lat_outflow_volume.add_beam(Vector3::zeros(), Vector3::new(0.0, 0.0, 100.0), 7.0, 7.0);

    // Four inflow pipes.
    let mut lat_inflow_volume = Lattice::new()?;
    lat_inflow_volume.add_beam(Vector3::zeros(), Vector3::new(15.0, 0.0, -51.0), 7.0, 7.0);
    lat_inflow_volume.add_beam(Vector3::zeros(), Vector3::new(-15.0, 0.0, -51.0), 7.0, 7.0);
    lat_inflow_volume.add_beam(Vector3::zeros(), Vector3::new(0.0, -15.0, -51.0), 7.0, 7.0);
    lat_inflow_volume.add_beam(Vector3::zeros(), Vector3::new(0.0, 15.0, -51.0), 7.0, 7.0);

    // Combine both to create the fluid volume.
    let vox_outflow = Voxels::from_lattice(&lat_outflow_volume)?;
    let vox_inflow = Voxels::from_lattice(&lat_inflow_volume)?;
    let mut vox_fluid_volume = vox_outflow.try_clone()?;
    vox_fluid_volume.bool_add(&vox_inflow);

    // Create the actual vessel by offsetting the fluid volume.
    let mut vox_vessel = vox_fluid_volume.vox_offset(1.0)?;
    let bounds = vox_vessel.bounding_box();

    // Fill gaps in triangular structure from Z=0 downwards.
    vox_vessel.project_z_slice(0.0, bounds.min().z);

    // This box is used to trim away the shell at top and bottom.
    let mut trim_min = bounds.min();
    let mut trim_max = bounds.max();
    trim_min.z = -50.0;
    trim_max.z = 100.0;
    let bbox_trim = BBox3::new(trim_min, trim_max);

    // Create a flange box from the trim bounds, with 5mm height at the bottom.
    let mut flange_max = bbox_trim.max();
    flange_max.z = bbox_trim.min().z + 5.0;
    let bbox_flange = BBox3::new(bbox_trim.min(), flange_max);

    // Add flange to vessel.
    let flange_mesh = Mesh::from_bbox(&bbox_flange)?;
    let flange_vox = Voxels::from_mesh(&flange_mesh)?;
    vox_vessel.bool_add(&flange_vox);

    // Subtract the fluid volume to generate the piping.
    vox_vessel.bool_subtract(&vox_fluid_volume);

    // Cut off to open the ends.
    vox_vessel.trim(bbox_trim)?;

    Ok(ManifoldParts {
        vox_fluid_volume,
        vox_vessel,
    })
}
