use nalgebra::Vector3;

use crate::cell_arrays::CellArray;
use crate::unit_cells::{CuboidCell, UnitCell};

/// Regular grid cell array that is conformal to a given ShapeKernel base shape.
pub struct ConformalCellArray {
    n_x: u32,
    n_y: u32,
    n_z: u32,
    unit_cells: Vec<Box<dyn UnitCell>>,
}

impl ConformalCellArray {
    /// Conformal grid for a `BaseBox`.
    pub fn from_box(shape: &shapekernel::BaseBox, n_x: u32, n_y: u32, n_z: u32) -> Self {
        let mut unit_cells: Vec<Box<dyn UnitCell>> = Vec::new();

        for ix in 1..=n_x {
            for iy in 1..=n_y {
                for iz in 1..=n_z {
                    let c01 = internal_box_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz - 1);
                    let c02 = internal_box_point(shape, n_x, n_y, n_z, ix, iy - 1, iz - 1);
                    let c03 = internal_box_point(shape, n_x, n_y, n_z, ix, iy, iz - 1);
                    let c04 = internal_box_point(shape, n_x, n_y, n_z, ix - 1, iy, iz - 1);
                    let c05 = internal_box_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz);
                    let c06 = internal_box_point(shape, n_x, n_y, n_z, ix, iy - 1, iz);
                    let c07 = internal_box_point(shape, n_x, n_y, n_z, ix, iy, iz);
                    let c08 = internal_box_point(shape, n_x, n_y, n_z, ix - 1, iy, iz);

                    unit_cells.push(Box::new(CuboidCell::new(
                        c01, c02, c03, c04, c05, c06, c07, c08,
                    )));
                }
            }
        }

        Self {
            n_x,
            n_y,
            n_z,
            unit_cells,
        }
    }

    /// Conformal grid for a `BaseLens`.
    pub fn from_lens(shape: &shapekernel::BaseLens, n_x: u32, n_y: u32, n_z: u32) -> Self {
        let mut unit_cells: Vec<Box<dyn UnitCell>> = Vec::new();

        for ix in 1..=n_x {
            for iy in 1..=n_y {
                for iz in 1..=n_z {
                    let c01 = internal_lens_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz - 1);
                    let c02 = internal_lens_point(shape, n_x, n_y, n_z, ix, iy - 1, iz - 1);
                    let c03 = internal_lens_point(shape, n_x, n_y, n_z, ix, iy, iz - 1);
                    let c04 = internal_lens_point(shape, n_x, n_y, n_z, ix - 1, iy, iz - 1);
                    let c05 = internal_lens_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz);
                    let c06 = internal_lens_point(shape, n_x, n_y, n_z, ix, iy - 1, iz);
                    let c07 = internal_lens_point(shape, n_x, n_y, n_z, ix, iy, iz);
                    let c08 = internal_lens_point(shape, n_x, n_y, n_z, ix - 1, iy, iz);

                    unit_cells.push(Box::new(CuboidCell::new(
                        c01, c02, c03, c04, c05, c06, c07, c08,
                    )));
                }
            }
        }

        Self {
            n_x,
            n_y,
            n_z,
            unit_cells,
        }
    }

    /// Conformal grid for a `BasePipeSegment`.
    pub fn from_pipe_segment(
        shape: &shapekernel::BasePipeSegment,
        n_x: u32,
        n_y: u32,
        n_z: u32,
    ) -> Self {
        let mut unit_cells: Vec<Box<dyn UnitCell>> = Vec::new();

        for ix in 1..=n_x {
            for iy in 1..=n_y {
                for iz in 1..=n_z {
                    let c01 = internal_segment_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz - 1);
                    let c02 = internal_segment_point(shape, n_x, n_y, n_z, ix, iy - 1, iz - 1);
                    let c03 = internal_segment_point(shape, n_x, n_y, n_z, ix, iy, iz - 1);
                    let c04 = internal_segment_point(shape, n_x, n_y, n_z, ix - 1, iy, iz - 1);
                    let c05 = internal_segment_point(shape, n_x, n_y, n_z, ix - 1, iy - 1, iz);
                    let c06 = internal_segment_point(shape, n_x, n_y, n_z, ix, iy - 1, iz);
                    let c07 = internal_segment_point(shape, n_x, n_y, n_z, ix, iy, iz);
                    let c08 = internal_segment_point(shape, n_x, n_y, n_z, ix - 1, iy, iz);

                    unit_cells.push(Box::new(CuboidCell::new(
                        c01, c02, c03, c04, c05, c06, c07, c08,
                    )));
                }
            }
        }

        Self {
            n_x,
            n_y,
            n_z,
            unit_cells,
        }
    }

    pub fn n_x(&self) -> u32 {
        self.n_x
    }
    pub fn n_y(&self) -> u32 {
        self.n_y
    }
    pub fn n_z(&self) -> u32 {
        self.n_z
    }
}

impl CellArray for ConformalCellArray {
    fn unit_cells(&self) -> &[Box<dyn UnitCell>] {
        &self.unit_cells
    }
}

fn internal_box_point(
    shape: &shapekernel::BaseBox,
    n_x: u32,
    n_y: u32,
    n_z: u32,
    x: u32,
    y: u32,
    z: u32,
) -> Vector3<f32> {
    // Mirror the original C# parameter mapping.
    let length_ratio = (z as f32 / n_z as f32) - 0.0; // 0..1
    let width_ratio = (2.0 * x as f32 / n_x as f32) - 1.0; // -1..+1
    let depth_ratio = (2.0 * y as f32 / n_y as f32) - 1.0; // -1..+1
    shape.surface_point(width_ratio, depth_ratio, length_ratio)
}

fn internal_lens_point(
    shape: &shapekernel::BaseLens,
    n_x: u32,
    n_y: u32,
    n_z: u32,
    x: u32,
    y: u32,
    z: u32,
) -> Vector3<f32> {
    let phi_ratio = (z as f32 / n_z as f32) - 0.0; // 0..1
    let height_ratio = (x as f32 / n_x as f32) - 0.0; // 0..1
    let radius_ratio = (y as f32 / n_y as f32) - 0.0; // 0..1
    shape.surface_point(height_ratio, phi_ratio, radius_ratio)
}

fn internal_segment_point(
    shape: &shapekernel::BasePipeSegment,
    n_x: u32,
    n_y: u32,
    n_z: u32,
    x: u32,
    y: u32,
    z: u32,
) -> Vector3<f32> {
    let phi_ratio = (z as f32 / n_z as f32) - 0.0; // 0..1
    let length_ratio = (x as f32 / n_x as f32) - 0.0; // 0..1
    let radius_ratio = (y as f32 / n_y as f32) - 0.0; // 0..1
    shape.surface_point(length_ratio, phi_ratio, radius_ratio)
}

/// Helper shapes used by the conformal lattice examples.
pub struct ConformalShowcaseShapes;

impl ConformalShowcaseShapes {
    pub fn box_01() -> shapekernel::BaseBox {
        let mut bx = shapekernel::BaseBox::new(shapekernel::LocalFrame::new(), 100.0, 100.0, 100.0);
        bx.set_depth(shapekernel::LineModulation::new_func(depth_01));
        bx.set_width(shapekernel::LineModulation::new_func(width_01));
        bx
    }

    pub fn lens_01() -> shapekernel::BaseLens {
        let mut lens = shapekernel::BaseLens::new(shapekernel::LocalFrame::new(), 1.0, 20.0, 40.0);
        lens.set_height(
            shapekernel::SurfaceModulation::new_func(lower_lens_01),
            shapekernel::SurfaceModulation::new_func(upper_lens_01),
        );
        lens
    }

    pub fn segment_01() -> shapekernel::BasePipeSegment {
        let mut seg = shapekernel::BasePipeSegment::new(
            shapekernel::LocalFrame::new(),
            100.0,
            20.0,
            40.0,
            shapekernel::LineModulation::new_const(0.0),
            shapekernel::LineModulation::new_func(phi_range_01),
            shapekernel::PipeSegmentMethod::MidRange,
        );
        seg.set_radius(
            shapekernel::SurfaceModulation::new_func(inner_radius_01),
            shapekernel::SurfaceModulation::new_func(outer_radius_01),
        );
        seg
    }
}

fn width_01(length_ratio: f32) -> f32 {
    60.0 + 20.0 * (5.0 * length_ratio).cos()
}

fn depth_01(length_ratio: f32) -> f32 {
    80.0 - 40.0 * (3.0 * length_ratio).cos()
}

fn lower_lens_01(_phi: f32, radius_ratio: f32) -> f32 {
    -20.0 + 20.0 * radius_ratio
}

fn upper_lens_01(_phi: f32, radius_ratio: f32) -> f32 {
    20.0 + 5.0 * (2.0 * radius_ratio).cos()
}

fn phi_range_01(length_ratio: f32) -> f32 {
    std::f32::consts::PI - 0.45 * std::f32::consts::PI * (3.0 * length_ratio).cos()
}

fn inner_radius_01(_phi: f32, length_ratio: f32) -> f32 {
    20.0 + 10.0 * length_ratio
}

fn outer_radius_01(phi: f32, length_ratio: f32) -> f32 {
    inner_radius_01(phi, length_ratio) + 15.0 + 5.0 * (4.0 * phi).cos()
}
