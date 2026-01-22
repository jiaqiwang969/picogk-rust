//! ShapeKernel helper functions (rough equivalent of the C# `Sh` static class).

use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering};

use nalgebra::Vector3;
use picogk::{ColorFloat, Library};

use crate::utils::spline_operations;
use crate::utils::vec_operations;

/// Export a voxel field as an STL file (via marching cubes).
pub fn export_voxels_to_stl<P: AsRef<Path>>(
    voxels: &picogk::Voxels,
    path: P,
) -> picogk::Result<()> {
    let mesh = voxels.as_mesh()?;
    mesh.save_stl(path)
}

/// Export a voxel field as an OpenVDB `.vdb` file.
pub fn export_voxels_to_vdb<P: AsRef<Path>>(
    voxels: &picogk::Voxels,
    path: P,
) -> picogk::Result<()> {
    voxels.save_vdb(path)
}

/// Export a voxel field as a CLI slice file.
pub fn export_voxels_to_cli<P: AsRef<Path>>(
    voxels: &picogk::Voxels,
    path: P,
    layer_height_mm: f32,
    format: picogk::CliFormat,
    use_abs_xy_origin: bool,
) -> picogk::Result<()> {
    voxels.save_cli_file(path, layer_height_mm, format, use_abs_xy_origin)
}

/// Export a voxel field as a CLI slice file using C#-style defaults.
pub fn export_voxels_to_cli_default<P: AsRef<Path>>(
    voxels: &picogk::Voxels,
    path: P,
) -> picogk::Result<()> {
    voxels.save_cli_file_default(path)
}

/// Create a new voxel field by offsetting `voxels` by `dist_mm`.
pub fn vox_offset(voxels: &picogk::Voxels, dist_mm: f32) -> picogk::Result<picogk::Voxels> {
    let mut out = voxels.duplicate()?;
    out.offset(dist_mm);
    Ok(out)
}

/// Create a new voxel field by smoothing `voxels` by `smooth_mm`.
pub fn vox_smoothen(voxels: &picogk::Voxels, smooth_mm: f32) -> picogk::Result<picogk::Voxels> {
    let mut out = voxels.duplicate()?;
    out.smoothen(smooth_mm);
    Ok(out)
}

/// Create a new voxel field by applying "over offset" (fillet-like rounding).
pub fn vox_over_offset(
    voxels: &picogk::Voxels,
    first_offset_mm: f32,
    final_surface_dist_mm: f32,
) -> picogk::Result<picogk::Voxels> {
    voxels.vox_over_offset(first_offset_mm, final_surface_dist_mm)
}

/// Create a new voxel field by applying a fillet (over offset with final dist = 0).
pub fn vox_fillet(voxels: &picogk::Voxels, rounding_mm: f32) -> picogk::Result<picogk::Voxels> {
    voxels.vox_fillet(rounding_mm)
}

/// Create a new voxel field by projecting a Z slice range (extrusion of 2D slice).
pub fn vox_project_z_slice(
    voxels: &picogk::Voxels,
    start_z_mm: f32,
    end_z_mm: f32,
) -> picogk::Result<picogk::Voxels> {
    voxels.vox_project_z_slice(start_z_mm, end_z_mm)
}

/// Create a new voxel field by intersecting with an implicit SDF.
pub fn vox_intersect_implicit(
    voxels: &picogk::Voxels,
    implicit: &dyn picogk::Implicit,
) -> picogk::Result<picogk::Voxels> {
    voxels.vox_intersect_implicit(implicit)
}

/// Boolean union of two voxel fields.
pub fn vox_union(a: &picogk::Voxels, b: &picogk::Voxels) -> picogk::Result<picogk::Voxels> {
    let mut out = a.duplicate()?;
    out.bool_add(b);
    Ok(out)
}

/// Boolean subtraction (a - b).
pub fn vox_subtract(a: &picogk::Voxels, b: &picogk::Voxels) -> picogk::Result<picogk::Voxels> {
    let mut out = a.duplicate()?;
    out.bool_subtract(b);
    Ok(out)
}

/// Boolean intersection (a ∩ b).
pub fn vox_intersect(a: &picogk::Voxels, b: &picogk::Voxels) -> picogk::Result<picogk::Voxels> {
    let mut out = a.duplicate()?;
    out.bool_intersect(b);
    Ok(out)
}

/// "Snap to surface": return the closest surface point to `pt`.
pub fn closest_surface_point(voxels: &picogk::Voxels, pt: Vector3<f32>) -> Option<Vector3<f32>> {
    voxels.closest_point_on_surface(pt)
}

/// "Project to surface": raycast from `pt` into `dir` and return the hit point.
pub fn projected_surface_point(
    voxels: &picogk::Voxels,
    pt: Vector3<f32>,
    dir: Vector3<f32>,
) -> Option<Vector3<f32>> {
    voxels.ray_cast_to_surface(pt, dir)
}

/// Bounding box of a voxel field.
pub fn bounding_box(voxels: &picogk::Voxels) -> picogk::BBox3 {
    voxels.bounding_box()
}

/// Create a shell by applying separate inner/outer offsets (and optional inner smoothing).
pub fn vox_shell(
    voxels: &picogk::Voxels,
    neg_offset_mm: f32,
    pos_offset_mm: f32,
    smooth_inner_mm: f32,
) -> picogk::Result<picogk::Voxels> {
    voxels.shell_with_offsets(neg_offset_mm, pos_offset_mm, smooth_inner_mm)
}

/// Boolean union of a list of voxel fields.
pub fn vox_union_all<'a, I>(voxels: I) -> picogk::Result<picogk::Voxels>
where
    I: IntoIterator<Item = &'a picogk::Voxels>,
{
    picogk::Voxels::combine_all(voxels)
}

/// Create a lattice from a point list / spline.
pub fn lattice_from_line(points: &[Vector3<f32>], beam: f32) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    lattice_add_line(&mut lattice, points, beam, true);
    Ok(lattice)
}

/// Add a point list / spline to an existing lattice.
pub fn lattice_add_line(
    lattice: &mut picogk::Lattice,
    points: &[Vector3<f32>],
    beam: f32,
    rounded: bool,
) {
    for i in 1..points.len() {
        lattice.add_beam_with_cap(points[i - 1], points[i], beam, beam, rounded);
    }
}

/// Create a node-only lattice from a point cloud (points are not connected).
pub fn lattice_from_points(points: &[Vector3<f32>], beam: f32) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    for &p in points {
        lattice.add_sphere(p, beam);
    }
    Ok(lattice)
}

/// Create a lattice from multiple point lists / splines.
pub fn lattice_from_edges(
    edges: &[Vec<Vector3<f32>>],
    beam: f32,
) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    for edge in edges {
        lattice_add_line(&mut lattice, edge, beam, true);
    }
    Ok(lattice)
}

/// Create a node-only lattice from a single point.
pub fn lattice_from_point(pt: Vector3<f32>, beam: f32) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    lattice.add_sphere(pt, beam);
    Ok(lattice)
}

/// Create a lattice from a grid by connecting rows and columns.
pub fn lattice_from_grid(grid: &[Vec<Vector3<f32>>], beam: f32) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    for row in grid {
        lattice_add_line(&mut lattice, row, beam, true);
    }

    let inv = crate::utils::grid_operations::inverse_grid(grid);
    for col in &inv {
        lattice_add_line(&mut lattice, col, beam, true);
    }

    Ok(lattice)
}

/// Create a lattice from a beam (constant radius).
pub fn lattice_from_beam(
    p0: Vector3<f32>,
    p1: Vector3<f32>,
    beam: f32,
    rounded: bool,
) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    lattice.add_beam_with_cap(p0, p1, beam, beam, rounded);
    Ok(lattice)
}

/// Create a lattice from a beam (variable radius).
pub fn lattice_from_beam_tapered(
    p0: Vector3<f32>,
    p1: Vector3<f32>,
    beam0: f32,
    beam1: f32,
    rounded: bool,
) -> picogk::Result<picogk::Lattice> {
    let mut lattice = picogk::Lattice::new()?;
    lattice.add_beam_with_cap(p0, p1, beam0, beam1, rounded);
    Ok(lattice)
}

// ========================================
// Viewer preview helpers
// ========================================

static GROUP_COUNTER: AtomicI32 = AtomicI32::new(0);

/// Reset the internal preview group counter back to 0.
pub fn reset_preview_groups() {
    GROUP_COUNTER.store(0, Ordering::SeqCst);
}

fn next_group_id() -> i32 {
    GROUP_COUNTER.fetch_add(1, Ordering::SeqCst)
}

fn with_alpha(color: ColorFloat, alpha: f32) -> ColorFloat {
    ColorFloat::new(color.r, color.g, color.b, alpha)
}

pub fn preview_mesh(
    mesh: picogk::Mesh,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let group = next_group_id();
    let viewer = Library::viewer()?;
    viewer.set_group_material(group, with_alpha(color, transparency), metallic, roughness);
    viewer.add(mesh, group);
    Ok(group)
}

pub fn preview_voxels(
    voxels: picogk::Voxels,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let group = next_group_id();
    let viewer = Library::viewer()?;
    viewer.set_group_material(group, with_alpha(color, transparency), metallic, roughness);
    viewer.add(voxels, group);
    Ok(group)
}

pub fn preview_lattice(
    lattice: picogk::Lattice,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let vox = picogk::Voxels::from_lattice(&lattice)?;
    preview_voxels(vox, color, transparency, metallic, roughness)
}

pub fn preview_point(
    point: Vector3<f32>,
    radius_mm: f32,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let vox = picogk::Voxels::sphere(point, radius_mm)?;
    preview_voxels(vox, color, transparency, metallic, roughness)
}

#[allow(clippy::too_many_arguments)]
pub fn preview_beam(
    p0: Vector3<f32>,
    r0: f32,
    p1: Vector3<f32>,
    r1: f32,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let mut lattice = picogk::Lattice::new()?;
    lattice.add_beam(p0, p1, r0, r1);
    preview_lattice(lattice, color, transparency, metallic, roughness)
}

pub fn preview_line(points: &[Vector3<f32>], color: ColorFloat) -> picogk::Result<i32> {
    let group = next_group_id();
    let viewer = Library::viewer()?;
    let mut line = picogk::PolyLine::new(color)?;
    for &p in points {
        line.add_vertex(p);
    }
    viewer.add(line, group);
    Ok(group)
}

pub fn preview_frame(frame: crate::LocalFrame, size_mm: f32) -> picogk::Result<()> {
    let origin = frame.position();
    let viewer = Library::viewer()?;

    let mut x_line = picogk::PolyLine::new(crate::cp::clr_red())?;
    x_line.add_vertex(origin);
    x_line.add_vertex(origin + size_mm * frame.local_x());
    x_line.add_arrow(0.2 * size_mm, None);

    let mut y_line = picogk::PolyLine::new(crate::cp::clr_green())?;
    y_line.add_vertex(origin);
    y_line.add_vertex(origin + size_mm * frame.local_y());
    y_line.add_arrow(0.2 * size_mm, None);

    let mut z_line = picogk::PolyLine::new(crate::cp::clr_blue())?;
    z_line.add_vertex(origin);
    z_line.add_vertex(origin + size_mm * frame.local_z());
    z_line.add_arrow(0.2 * size_mm, None);

    let group = next_group_id();
    viewer.add(x_line, group);
    viewer.add(y_line, group);
    viewer.add(z_line, group);

    Ok(())
}

pub fn preview_grid(grid: &[Vec<Vector3<f32>>], color: ColorFloat) -> picogk::Result<()> {
    for row in grid {
        preview_line(row, color)?;
    }
    let inv = crate::utils::grid_operations::inverse_grid(grid);
    for col in &inv {
        preview_line(col, color)?;
    }
    Ok(())
}

pub fn preview_edges(edges: &[Vec<Vector3<f32>>], color: ColorFloat) -> picogk::Result<()> {
    for edge in edges {
        preview_line(edge, color)?;
    }
    Ok(())
}

pub fn preview_point_cloud(
    points: &[Vector3<f32>],
    radius_mm: f32,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<()> {
    for &p in points {
        let _ = preview_point(p, radius_mm, color, transparency, metallic, roughness)?;
    }
    Ok(())
}

pub fn preview_frames(frames: &crate::Frames, size_mm: f32) -> picogk::Result<()> {
    let pts = crate::splines::Spline::points(frames, 100);
    let total_len = spline_operations::total_length(&pts);
    let mut n_samples = (2.0 * total_len / size_mm.max(f32::EPSILON)) as usize;
    n_samples = n_samples.max(2);
    for i in 0..n_samples {
        let lr = i as f32 / (n_samples - 1) as f32;
        let frame = frames.local_frame(lr);
        preview_frame(frame, size_mm)?;
    }
    Ok(())
}

pub fn preview_circle_section(
    frame: crate::LocalFrame,
    radius_mm: f32,
    color: ColorFloat,
    transparency: f32,
    metallic: f32,
    roughness: f32,
) -> picogk::Result<i32> {
    let mut lattice = picogk::Lattice::new()?;
    let p0 = frame.position();
    let p1 = p0 + frame.local_z(); // 1 mm along local Z (matches C# preview helper)
    lattice.add_beam_with_cap(p0, p1, radius_mm, radius_mm, false);
    preview_lattice(lattice, color, transparency, metallic, roughness)
}

pub fn preview_circle(
    frame: crate::LocalFrame,
    radius_mm: f32,
    color: ColorFloat,
) -> picogk::Result<i32> {
    let n_samples = 100usize;
    let mut points = Vec::with_capacity(n_samples);
    for i in 0..n_samples {
        let phi = 2.0 * std::f32::consts::PI / (n_samples as f32 - 1.0) * (i as f32);
        let rel = vec_operations::cyl_point(radius_mm, phi, 0.0);
        points.push(vec_operations::translate_point_onto_frame(&frame, rel));
    }
    preview_line(&points, color)
}

pub fn preview_circle_at(
    center: Vector3<f32>,
    radius_mm: f32,
    color: ColorFloat,
) -> picogk::Result<i32> {
    preview_circle(crate::LocalFrame::with_position(center), radius_mm, color)
}

pub fn preview_cylinder_wireframe(
    cyl: &crate::BaseCylinder,
    color: ColorFloat,
    radial_samples: u32,
    length_samples: u32,
) -> picogk::Result<()> {
    // Length samples (rings).
    for ls in 0..length_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 1.0;
        let length_ratio = if length_samples <= 1 {
            0.0
        } else {
            ls as f32 / (length_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let phi_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(cyl.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    // Radial samples (longitudinal curves).
    for rs in 0..radial_samples.max(1) {
        let n_samples = 1000usize;
        let radius_ratio = 1.0;
        let phi_ratio = rs as f32 / radial_samples.max(1) as f32;

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let length_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(cyl.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    Ok(())
}

pub fn preview_pipe_wireframe(
    pipe: &crate::BasePipe,
    color: ColorFloat,
    radial_samples: u32,
    length_samples: u32,
) -> picogk::Result<()> {
    // Length samples (outer rings).
    for ls in 0..length_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 1.0;
        let length_ratio = if length_samples <= 1 {
            0.0
        } else {
            ls as f32 / (length_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let phi_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(pipe.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    // Length samples (inner rings).
    for ls in 0..length_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 0.0;
        let length_ratio = if length_samples <= 1 {
            0.0
        } else {
            ls as f32 / (length_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let phi_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(pipe.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    // Radial samples (outer longitudinal curves).
    for rs in 0..radial_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 1.0;
        let phi_ratio = if radial_samples <= 1 {
            0.0
        } else {
            rs as f32 / (radial_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let length_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(pipe.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    // Radial samples (inner longitudinal curves).
    for rs in 0..radial_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 0.0;
        let phi_ratio = if radial_samples <= 1 {
            0.0
        } else {
            rs as f32 / (radial_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let length_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(pipe.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    Ok(())
}

pub fn preview_box_wireframe(bx: &crate::BaseBox, color: ColorFloat) -> picogk::Result<()> {
    // Lower face.
    let lower = [
        bx.surface_point(-1.0, -1.0, 0.0),
        bx.surface_point(-1.0, 1.0, 0.0),
        bx.surface_point(1.0, 1.0, 0.0),
        bx.surface_point(1.0, -1.0, 0.0),
        bx.surface_point(-1.0, -1.0, 0.0),
    ];
    let _ = preview_line(&lower, color)?;

    // Upper face.
    let upper = [
        bx.surface_point(-1.0, -1.0, 1.0),
        bx.surface_point(-1.0, 1.0, 1.0),
        bx.surface_point(1.0, 1.0, 1.0),
        bx.surface_point(1.0, -1.0, 1.0),
        bx.surface_point(-1.0, -1.0, 1.0),
    ];
    let _ = preview_line(&upper, color)?;

    // Side pillars.
    let _ = preview_line(
        &[
            bx.surface_point(-1.0, -1.0, 0.0),
            bx.surface_point(-1.0, -1.0, 1.0),
        ],
        color,
    )?;
    let _ = preview_line(
        &[
            bx.surface_point(-1.0, 1.0, 0.0),
            bx.surface_point(-1.0, 1.0, 1.0),
        ],
        color,
    )?;
    let _ = preview_line(
        &[
            bx.surface_point(1.0, 1.0, 0.0),
            bx.surface_point(1.0, 1.0, 1.0),
        ],
        color,
    )?;
    let _ = preview_line(
        &[
            bx.surface_point(1.0, -1.0, 0.0),
            bx.surface_point(1.0, -1.0, 1.0),
        ],
        color,
    )?;

    Ok(())
}

pub fn preview_bbox_wireframe(bbox: picogk::BBox3, color: ColorFloat) -> picogk::Result<()> {
    if bbox.is_empty() {
        return Ok(());
    }

    let min = bbox.min();
    let max = bbox.max();
    let center = (min + max) * 0.5;
    let base = Vector3::new(center.x, center.y, min.z);

    let size = max - min;
    let length = size.z;
    let width = size.x;
    let depth = size.y;

    let bx = crate::BaseBox::new(crate::LocalFrame::with_position(base), length, width, depth);
    preview_box_wireframe(&bx, color)
}

pub fn preview_ring_wireframe(
    ring: &crate::BaseRing,
    color: ColorFloat,
    radial_samples: u32,
    length_samples: u32,
) -> picogk::Result<()> {
    // Length samples.
    for ls in 0..length_samples.max(1) {
        let n_samples = 100usize;
        let radius_ratio = 1.0;
        let length_ratio = if length_samples <= 1 {
            0.0
        } else {
            ls as f32 / (length_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let phi_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(ring.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    // Radial samples.
    for rs in 0..radial_samples.max(1) {
        let n_samples = 500usize;
        let radius_ratio = 1.0;
        let phi_ratio = if radial_samples <= 1 {
            0.0
        } else {
            rs as f32 / (radial_samples - 1) as f32
        };

        let mut points = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let length_ratio = i as f32 / (n_samples as f32 - 1.0);
            points.push(ring.surface_point(length_ratio, phi_ratio, radius_ratio));
        }
        let _ = preview_line(&points, color)?;
    }

    Ok(())
}
