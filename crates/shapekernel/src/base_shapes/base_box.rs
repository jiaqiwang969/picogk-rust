use crate::base_shape::{BaseShape, MeshBaseShape, SurfaceBaseShape, VertexTransform};
use crate::frames::{Frames, LocalFrame};
use crate::modulations::LineModulation;
use crate::utils::MeshBuilder;
use nalgebra::Vector3;
use std::sync::Arc;

/// Parametric box base shape (optionally along a spine).
pub struct BaseBox {
    length_steps: i32,
    width_steps: i32,
    depth_steps: i32,
    width_modulation: LineModulation,
    depth_modulation: LineModulation,
    frames: Frames,
    transform: VertexTransform,
}

impl BaseBox {
    /// Create a box aligned with `frame.local_z` as the length direction.
    pub fn new(frame: LocalFrame, length_mm: f32, width_mm: f32, depth_mm: f32) -> Self {
        Self {
            frames: Frames::new(length_mm, frame, 1.0),
            length_steps: 5,
            width_steps: 5,
            depth_steps: 5,
            width_modulation: LineModulation::new_const(width_mm),
            depth_modulation: LineModulation::new_const(depth_mm),
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    /// Create a box along an existing spine (`frames`) with constant width/depth.
    pub fn from_frames(frames: Frames, width_mm: f32, depth_mm: f32) -> Self {
        Self {
            frames,
            length_steps: 500,
            width_steps: 5,
            depth_steps: 5,
            width_modulation: LineModulation::new_const(width_mm),
            depth_modulation: LineModulation::new_const(depth_mm),
            transform: Arc::new(crate::base_shape::no_transform),
        }
    }

    pub fn set_width(&mut self, modulation: LineModulation) {
        self.width_modulation = modulation;
        self.width_steps = 500;
        self.length_steps = 500;
    }

    pub fn set_depth(&mut self, modulation: LineModulation) {
        self.depth_modulation = modulation;
        self.depth_steps = 500;
        self.length_steps = 500;
    }

    pub fn set_width_steps(&mut self, steps: i32) {
        self.width_steps = steps.max(5);
    }

    pub fn set_depth_steps(&mut self, steps: i32) {
        self.depth_steps = steps.max(5);
    }

    pub fn set_length_steps(&mut self, steps: i32) {
        self.length_steps = steps.max(5);
    }

    pub fn set_transformation(&mut self, trafo: VertexTransform) {
        self.transform = trafo;
    }

    fn depth_ratio_from_step(&self, step: i32) -> f32 {
        // -1 .. +1
        let mut r = 1.0 / (self.depth_steps as f32 - 1.0) * (step as f32);
        r = 2.0 * r - 1.0;
        r
    }

    fn width_ratio_from_step(&self, step: i32) -> f32 {
        // -1 .. +1
        let mut r = 1.0 / (self.width_steps as f32 - 1.0) * (step as f32);
        r = 2.0 * r - 1.0;
        r
    }

    fn length_ratio_from_step(&self, step: i32) -> f32 {
        // 0 .. +1
        1.0 / (self.length_steps as f32 - 1.0) * (step as f32)
    }

    fn depth_at(&self, length_ratio: f32) -> f32 {
        self.depth_modulation.get(length_ratio)
    }

    fn width_at(&self, length_ratio: f32) -> f32 {
        self.width_modulation.get(length_ratio)
    }

    /// Surface query (width_ratio in [-1,1], depth_ratio in [-1,1], length_ratio in [0,1]).
    pub fn surface_point(
        &self,
        width_ratio: f32,
        depth_ratio: f32,
        length_ratio: f32,
    ) -> Vector3<f32> {
        let spine_pos = self.frames.vec_get_spine_along_length(length_ratio);
        let local_x = self.frames.vec_get_local_x_along_length(length_ratio);
        let local_y = self.frames.vec_get_local_y_along_length(length_ratio);

        let x = 0.5 * width_ratio * self.width_at(length_ratio);
        let y = 0.5 * depth_ratio * self.depth_at(length_ratio);
        let pt = spine_pos + x * local_x + y * local_y;

        (self.transform)(pt)
    }

    fn add_top_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_len = self.length_steps - 1;
        let lr = self.length_ratio_from_step(i_len);

        for i_w in 1..self.width_steps {
            let wr1 = self.width_ratio_from_step(i_w - 1);
            let wr2 = self.width_ratio_from_step(i_w);

            for i_d in 1..self.depth_steps {
                let dr1 = self.depth_ratio_from_step(i_d - 1);
                let dr2 = self.depth_ratio_from_step(i_d);

                let p0 = self.surface_point(wr1, dr1, lr);
                let p1 = self.surface_point(wr1, dr2, lr);
                let p2 = self.surface_point(wr2, dr2, lr);
                let p3 = self.surface_point(wr2, dr1, lr);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_bottom_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let lr = self.length_ratio_from_step(0);

        for i_w in 1..self.width_steps {
            let wr1 = self.width_ratio_from_step(i_w - 1);
            let wr2 = self.width_ratio_from_step(i_w);

            for i_d in 1..self.depth_steps {
                let dr1 = self.depth_ratio_from_step(i_d - 1);
                let dr2 = self.depth_ratio_from_step(i_d);

                let p0 = self.surface_point(wr1, dr1, lr);
                let p1 = self.surface_point(wr1, dr2, lr);
                let p2 = self.surface_point(wr2, dr2, lr);
                let p3 = self.surface_point(wr2, dr1, lr);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_front_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_w = 0;
        let wr = self.width_ratio_from_step(i_w);

        for i_len in 1..self.length_steps {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_d in 1..self.depth_steps {
                let dr1 = self.depth_ratio_from_step(i_d - 1);
                let dr2 = self.depth_ratio_from_step(i_d);

                let p0 = self.surface_point(wr, dr1, lr1);
                let p1 = self.surface_point(wr, dr2, lr1);
                let p2 = self.surface_point(wr, dr2, lr2);
                let p3 = self.surface_point(wr, dr1, lr2);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_back_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_w = self.width_steps - 1;
        let wr = self.width_ratio_from_step(i_w);

        for i_len in 1..self.length_steps {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_d in 1..self.depth_steps {
                let dr1 = self.depth_ratio_from_step(i_d - 1);
                let dr2 = self.depth_ratio_from_step(i_d);

                let p0 = self.surface_point(wr, dr1, lr1);
                let p1 = self.surface_point(wr, dr2, lr1);
                let p2 = self.surface_point(wr, dr2, lr2);
                let p3 = self.surface_point(wr, dr1, lr2);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_left_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_d = 0;
        let dr = self.depth_ratio_from_step(i_d);

        for i_len in 1..self.length_steps {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_w in 1..self.width_steps {
                let wr1 = self.width_ratio_from_step(i_w - 1);
                let wr2 = self.width_ratio_from_step(i_w);

                let p0 = self.surface_point(wr1, dr, lr1);
                let p1 = self.surface_point(wr2, dr, lr1);
                let p2 = self.surface_point(wr2, dr, lr2);
                let p3 = self.surface_point(wr1, dr, lr2);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }

    fn add_right_surface(&self, mesh: &mut MeshBuilder, flip: bool) {
        let i_d = self.depth_steps - 1;
        let dr = self.depth_ratio_from_step(i_d);

        for i_len in 1..self.length_steps {
            let lr1 = self.length_ratio_from_step(i_len - 1);
            let lr2 = self.length_ratio_from_step(i_len);

            for i_w in 1..self.width_steps {
                let wr1 = self.width_ratio_from_step(i_w - 1);
                let wr2 = self.width_ratio_from_step(i_w);

                let p0 = self.surface_point(wr1, dr, lr1);
                let p1 = self.surface_point(wr2, dr, lr1);
                let p2 = self.surface_point(wr2, dr, lr2);
                let p3 = self.surface_point(wr1, dr, lr2);

                if !flip {
                    mesh.add_triangle_vertices(p0, p1, p2);
                    mesh.add_triangle_vertices(p0, p2, p3);
                } else {
                    mesh.add_triangle_vertices(p0, p2, p1);
                    mesh.add_triangle_vertices(p0, p3, p2);
                }
            }
        }
    }
}

impl MeshBaseShape for BaseBox {
    fn msh_construct(&self) -> picogk::Result<picogk::Mesh> {
        let mut mesh = MeshBuilder::new()?;
        self.add_top_surface(&mut mesh, true);
        self.add_bottom_surface(&mut mesh, false);
        self.add_front_surface(&mut mesh, true);
        self.add_back_surface(&mut mesh, false);
        self.add_right_surface(&mut mesh, true);
        self.add_left_surface(&mut mesh, false);
        Ok(mesh.into_mesh())
    }
}

impl BaseShape for BaseBox {
    fn vox_construct(&self) -> picogk::Result<picogk::Voxels> {
        let mesh = self.msh_construct()?;
        picogk::Voxels::from_mesh(&mesh)
    }
}

impl SurfaceBaseShape for BaseBox {
    fn vec_get_surface_point(&self, ratio1: f32, ratio2: f32, ratio3: f32) -> Vector3<f32> {
        self.surface_point(ratio1, ratio2, ratio3)
    }
}
