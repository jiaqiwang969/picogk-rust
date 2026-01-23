// SPDX-License-Identifier: CC0-1.0
//
// This file is a Rust port of:
// `/Users/jqwang/166-leap71/rust-移植/Coding4Engineers/code/chapter_15/chapter_15.cs` (ShowBoxesInCircles.Run)
//
// The upstream example code is released under CC0 (public domain dedication).

use nalgebra::Matrix4;
use nalgebra::Vector3;
use picogk::{Mesh, Result};

use crate::chapter15::transformed_box::BaseBox;

fn world_from_position_forward_up(
    position: Vector3<f32>,
    forward: Vector3<f32>,
    up: Vector3<f32>,
) -> Matrix4<f32> {
    // Column-vector convention:
    // - columns 0..2 are the world-space basis vectors
    // - column 3 is translation
    let forward = if forward.norm() > 1e-6 {
        forward.normalize()
    } else {
        Vector3::new(0.0, 0.0, 1.0)
    };

    let up = if up.norm() > 1e-6 {
        up.normalize()
    } else {
        Vector3::new(0.0, 0.0, 1.0)
    };

    let mut right = up.cross(&forward);
    if right.norm() <= 1e-6 {
        // Degenerate: pick a different reference up.
        let fallback_up = if forward.z.abs() > 0.99 {
            Vector3::new(0.0, 1.0, 0.0)
        } else {
            Vector3::new(0.0, 0.0, 1.0)
        };
        right = fallback_up.cross(&forward);
    }
    right = right.normalize();
    let up2 = forward.cross(&right).normalize();

    Matrix4::new(
        right.x, up2.x, forward.x, position.x, right.y, up2.y, forward.y, position.y, right.z,
        up2.z, forward.z, position.z, 0.0, 0.0, 0.0, 1.0,
    )
}

/// Port of `ShowBoxesInCircles.Run()`.
///
/// Builds a number of boxes on a circle, each one oriented to face a "look-at" point.
pub fn build_boxes_in_circles(
    count: usize,
    radius_mm: f32,
    box_size_mm: Vector3<f32>,
    look_at_point: Vector3<f32>,
) -> Result<Vec<Mesh>> {
    let up = Vector3::new(0.0, 0.0, 1.0);
    let angle = 2.0 * std::f32::consts::PI / count as f32;

    let mut base = BaseBox::with_size(box_size_mm);
    let scale = base.transform;

    let mut meshes = Vec::with_capacity(count);
    let mut pos = Vector3::zeros();

    for n in 0..count {
        pos.x = radius_mm * (angle * n as f32).sin();
        pos.y = radius_mm * (angle * n as f32).cos();
        pos.z = 0.0;

        let forward = look_at_point - pos;
        let world = world_from_position_forward_up(pos, forward, up);

        // Apply scale first, then world transform.
        base.transform = world * scale;
        meshes.push(base.construct()?);
    }

    Ok(meshes)
}

pub fn build_boxes_in_circles_default() -> Result<Vec<Mesh>> {
    build_boxes_in_circles(
        30,
        80.0,
        Vector3::new(10.0, 10.0, 15.0),
        Vector3::new(0.0, 0.0, 100.0),
    )
}
