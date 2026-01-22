use nalgebra::Vector3;

use crate::cell_arrays::CellArray;
use crate::unit_cells::{CuboidCell, UnitCell};

/// Regular grid cell array that covers the bounding box of a voxel field.
pub struct RegularCellArray {
    dx: f32,
    dy: f32,
    dz: f32,
    noise_level: f32,
    unit_cells: Vec<Box<dyn UnitCell>>,
}

impl RegularCellArray {
    /// Create a regular cell array that covers the bounding box of `voxels`.
    ///
    /// `noise_level` is clamped to `[0, 0.3]` and controls random corner jitter.
    pub fn new(voxels: &picogk::Voxels, dx: f32, dy: f32, dz: f32, noise_level: f32) -> Self {
        let dx = dx.abs();
        let dy = dy.abs();
        let dz = dz.abs();
        let noise_level = noise_level.abs().clamp(0.0, 0.3);

        let (_vol, bbox) = voxels.calculate_properties();
        let min = bbox.min();
        let max = bbox.max();

        let mut unit_cells: Vec<Box<dyn UnitCell>> = Vec::new();

        // C# loops are inclusive on the upper bound.
        let mut x = min.x - 0.5 * dx;
        while x <= max.x + 0.5 * dx + 1e-6 {
            let mut y = min.y - 0.5 * dy;
            while y <= max.y + 0.5 * dy + 1e-6 {
                let mut z = min.z - 0.5 * dz;
                while z <= max.z + 0.5 * dz + 1e-6 {
                    let c01 = corner_with_noise(x, y, z, dx, dy, dz, noise_level);
                    let c02 = corner_with_noise(x, y + dy, z, dx, dy, dz, noise_level);
                    let c03 = corner_with_noise(x + dx, y + dy, z, dx, dy, dz, noise_level);
                    let c04 = corner_with_noise(x + dx, y, z, dx, dy, dz, noise_level);
                    let c05 = corner_with_noise(x, y, z + dz, dx, dy, dz, noise_level);
                    let c06 = corner_with_noise(x, y + dy, z + dz, dx, dy, dz, noise_level);
                    let c07 = corner_with_noise(x + dx, y + dy, z + dz, dx, dy, dz, noise_level);
                    let c08 = corner_with_noise(x + dx, y, z + dz, dx, dy, dz, noise_level);

                    unit_cells.push(Box::new(CuboidCell::new(
                        c01, c02, c03, c04, c05, c06, c07, c08,
                    )));
                    z += dz;
                }
                y += dy;
            }
            x += dx;
        }

        Self {
            dx,
            dy,
            dz,
            noise_level,
            unit_cells,
        }
    }

    pub fn dx(&self) -> f32 {
        self.dx
    }
    pub fn dy(&self) -> f32 {
        self.dy
    }
    pub fn dz(&self) -> f32 {
        self.dz
    }
    pub fn noise_level(&self) -> f32 {
        self.noise_level
    }
}

impl CellArray for RegularCellArray {
    fn unit_cells(&self) -> &[Box<dyn UnitCell>] {
        &self.unit_cells
    }
}

/// A regular grid that consists of just a single unit cell.
pub struct RegularUnitCell {
    dx: f32,
    dy: f32,
    dz: f32,
    noise_level: f32,
    unit_cells: Vec<Box<dyn UnitCell>>,
}

impl RegularUnitCell {
    /// Create a single cuboid unit cell centered around the XY origin.
    pub fn new(dx: f32, dy: f32, dz: f32, noise_level: f32) -> Self {
        let dx = dx.abs();
        let dy = dy.abs();
        let dz = dz.abs();
        let noise_level = noise_level.abs().clamp(0.0, 0.3);

        let x = -0.5 * dx;
        let y = -0.5 * dy;
        let z = 0.0f32;

        let c01 = corner_with_noise(x, y, z, dx, dy, dz, noise_level);
        let c02 = corner_with_noise(x, y + dy, z, dx, dy, dz, noise_level);
        let c03 = corner_with_noise(x + dx, y + dy, z, dx, dy, dz, noise_level);
        let c04 = corner_with_noise(x + dx, y, z, dx, dy, dz, noise_level);
        let c05 = corner_with_noise(x, y, z + dz, dx, dy, dz, noise_level);
        let c06 = corner_with_noise(x, y + dy, z + dz, dx, dy, dz, noise_level);
        let c07 = corner_with_noise(x + dx, y + dy, z + dz, dx, dy, dz, noise_level);
        let c08 = corner_with_noise(x + dx, y, z + dz, dx, dy, dz, noise_level);

        let unit_cells: Vec<Box<dyn UnitCell>> = vec![Box::new(CuboidCell::new(
            c01, c02, c03, c04, c05, c06, c07, c08,
        ))];

        Self {
            dx,
            dy,
            dz,
            noise_level,
            unit_cells,
        }
    }

    pub fn dx(&self) -> f32 {
        self.dx
    }
    pub fn dy(&self) -> f32 {
        self.dy
    }
    pub fn dz(&self) -> f32 {
        self.dz
    }
    pub fn noise_level(&self) -> f32 {
        self.noise_level
    }
}

impl CellArray for RegularUnitCell {
    fn unit_cells(&self) -> &[Box<dyn UnitCell>] {
        &self.unit_cells
    }
}

fn corner_with_noise(
    x: f32,
    y: f32,
    z: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    noise_level: f32,
) -> Vector3<f32> {
    // C# seeds a `Random` per corner based on (x,y,z).
    let i_x = (x * 1000.0) as i32;
    let i_y = (y * 1000.0) as i32;
    let i_z = (z * 1000.0) as i32;
    let seed_i = i_x.wrapping_mul(i_y).wrapping_mul(i_z);
    let seed = seed_i as u32 as u64;
    let mut rng = shapekernel::uf::UfRandom::seeded(seed);

    let noise = Vector3::new(
        shapekernel::uf::random_linear_with_rng(-noise_level * dx, noise_level * dx, &mut rng),
        shapekernel::uf::random_linear_with_rng(-noise_level * dy, noise_level * dy, &mut rng),
        shapekernel::uf::random_linear_with_rng(-noise_level * dz, noise_level * dz, &mut rng),
    );

    Vector3::new(x, y, z) + noise
}
