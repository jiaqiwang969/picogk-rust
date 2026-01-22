use crate::splines::{ControlPointSpline, Spline};
use crate::utils::vec_operations;
use nalgebra::Vector3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CylindricalDirection {
    Radial,
    Tangential,
    Z,
}

/// A helper for building a spline from relative/absolute steps in cylindrical space.
#[derive(Debug, Clone)]
pub struct CylindricalControlSpline {
    control_points: Vec<Vector3<f32>>,
}

impl CylindricalControlSpline {
    pub fn new(start: Vector3<f32>) -> Self {
        Self {
            control_points: vec![start],
        }
    }

    pub fn control_points(&self) -> &[Vector3<f32>] {
        &self.control_points
    }

    pub fn add_relative_step(&mut self, dir: CylindricalDirection, step_len: f32) {
        let last = *self
            .control_points
            .last()
            .expect("control_points must contain at least one point");

        let new_pos = match dir {
            CylindricalDirection::Z => last + step_len * Vector3::z(),
            CylindricalDirection::Radial => {
                let radial = vec_operations::planar_dir(last);
                last + step_len * radial
            }
            CylindricalDirection::Tangential => {
                let radial = vec_operations::planar_dir(last);
                let tangential = Vector3::z().cross(&radial);
                last + step_len * tangential
            }
        };

        self.control_points.push(new_pos);
    }

    pub fn add_absolute_step(&mut self, dir: CylindricalDirection, new_value: f32) {
        let last = *self
            .control_points
            .last()
            .expect("control_points must contain at least one point");

        match dir {
            CylindricalDirection::Z => self
                .control_points
                .push(vec_operations::set_z(last, new_value)),
            CylindricalDirection::Radial => self
                .control_points
                .push(vec_operations::set_radius(last, new_value)),
            CylindricalDirection::Tangential => {
                // C# ShapeKernel does not define an absolute tangential setter.
            }
        }
    }
}

impl Spline for CylindricalControlSpline {
    fn point_at(&self, length_ratio: f32) -> Vector3<f32> {
        ControlPointSpline::new(self.control_points.clone()).point_at(length_ratio)
    }

    fn points(&self, samples: usize) -> Vec<Vector3<f32>> {
        ControlPointSpline::new(self.control_points.clone()).points(samples)
    }
}
