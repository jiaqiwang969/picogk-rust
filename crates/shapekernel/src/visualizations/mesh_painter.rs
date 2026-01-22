use crate::utils::MeshBuilder;
use crate::visualizations::ColorScale;
use nalgebra::Vector3;
use picogk::{ColorFloat, Mesh, Result, Vector3Ext};

pub type ColorScaleFunc = dyn Fn(Vector3<f32>, Vector3<f32>, Vector3<f32>) -> f32 + Send + Sync;

pub struct MeshPainter;

impl MeshPainter {
    /// Divide a mesh into sub-meshes based on local overhang angle.
    ///
    /// Ported from C# `MeshPainter.PreviewOverhangAngle`, but returns meshes instead of previewing.
    /// Overhang angle is in degrees: 0 is vertical, 90 is horizontal.
    pub fn split_overhang_angle(
        mesh: &Mesh,
        scale: &dyn ColorScale,
        show_only_down_facing: bool,
        classes: usize,
    ) -> Result<Vec<(Mesh, ColorFloat)>> {
        let classes = classes.max(2);
        let min_angle = scale.f_get_min_value();
        let max_angle = scale.f_get_max_value();
        let d_angle = (max_angle - min_angle) / (classes as f32 - 1.0);

        let mut submeshes = Vec::with_capacity(classes);
        for _ in 0..classes {
            submeshes.push(MeshBuilder::new()?);
        }

        for i in 0..mesh.triangle_count() {
            let (a, b, c) = mesh.get_triangle_vertices(i)?;
            let normal = (a - b).cross(&(c - b)).normalized();

            let dr = (normal.x * normal.x + normal.y * normal.y).sqrt();
            let dz = normal.z.abs();
            let mut angle = dz.atan2(dr) / std::f32::consts::PI * 180.0;
            angle = angle.clamp(0.0, 90.0);

            // Keep C# behavior as-is (note: the sign convention depends on triangle winding).
            if show_only_down_facing && normal.z < 0.0 {
                angle = 0.0;
            }

            let denom = (max_angle - min_angle).max(f32::EPSILON);
            let ratio = ((angle - min_angle) / denom).clamp(0.0, 1.0);
            let idx = (ratio * (classes as f32 - 1.0)) as usize;
            let idx = idx.min(classes - 1);
            submeshes[idx].add_triangle_vertices(a, b, c);
        }

        Ok(submeshes
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    m.into_mesh(),
                    scale.clr_get_color(min_angle + i as f32 * d_angle),
                )
            })
            .collect())
    }

    /// Divide a mesh into sub-meshes based on a custom per-triangle scalar property.
    ///
    /// Ported from C# `MeshPainter.PreviewCustomProperty`, but returns meshes instead of previewing.
    pub fn split_custom_property(
        mesh: &Mesh,
        scale: &dyn ColorScale,
        color_func: &ColorScaleFunc,
        classes: usize,
    ) -> Result<Vec<(Mesh, ColorFloat)>> {
        let classes = classes.max(2);
        let min_value = scale.f_get_min_value();
        let max_value = scale.f_get_max_value();
        let d_value = (max_value - min_value) / (classes as f32 - 1.0);

        let mut submeshes = Vec::with_capacity(classes);
        for _ in 0..classes {
            submeshes.push(MeshBuilder::new()?);
        }

        for i in 0..mesh.triangle_count() {
            let (a, b, c) = mesh.get_triangle_vertices(i)?;

            let value = (color_func)(a, b, c);
            let denom = (max_value - min_value).max(f32::EPSILON);
            let ratio = ((value - min_value) / denom).clamp(0.0, 1.0);

            let idx = (ratio * (classes as f32 - 1.0)) as usize;
            let idx = idx.min(classes - 1);
            submeshes[idx].add_triangle_vertices(a, b, c);
        }

        Ok(submeshes
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                (
                    m.into_mesh(),
                    scale.clr_get_color(min_value + i as f32 * d_value),
                )
            })
            .collect())
    }
}
