//! Random deformation field with tri-linear interpolation (ported from C# `RandomDeformationField`).

use nalgebra::Vector3;

/// Stores a regular 3D grid of random vectors and provides tri-linear interpolation.
pub struct RandomDeformationField {
    bbox: picogk::BBox3,
    x_samples: u32,
    y_samples: u32,
    z_samples: u32,
    grid_points: Vec<Vector3<f32>>,
    noise_vectors: Vec<Vector3<f32>>,
}

impl RandomDeformationField {
    pub fn new(bbox: picogk::BBox3, resolution_mm: f32, min_value: f32, max_value: f32) -> Self {
        let size = bbox.size();
        let x_samples = (size.x / resolution_mm) as u32 + 1;
        let y_samples = (size.y / resolution_mm) as u32 + 1;
        let z_samples = (size.z / resolution_mm) as u32 + 1;

        let count_x = (x_samples + 1) as usize;
        let count_y = (y_samples + 1) as usize;
        let count_z = (z_samples + 1) as usize;
        let total = count_x * count_y * count_z;

        let mut grid_points = vec![Vector3::zeros(); total];
        let mut noise_vectors = vec![Vector3::zeros(); total];

        let min = bbox.min();
        let sx = size.x / x_samples.max(1) as f32;
        let sy = size.y / y_samples.max(1) as f32;
        let sz = size.z / z_samples.max(1) as f32;

        for ix in 0..=x_samples {
            for iy in 0..=y_samples {
                for iz in 0..=z_samples {
                    let x = sx * ix as f32 + min.x;
                    let y = sy * iy as f32 + min.y;
                    let z = sz * iz as f32 + min.z;

                    let idx = index(ix, iy, iz, y_samples, z_samples);
                    grid_points[idx] = Vector3::new(x, y, z);
                    noise_vectors[idx] = Vector3::new(
                        shapekernel::uf::random_linear(min_value, max_value),
                        shapekernel::uf::random_linear(min_value, max_value),
                        shapekernel::uf::random_linear(min_value, max_value),
                    );
                }
            }
        }

        Self {
            bbox,
            x_samples,
            y_samples,
            z_samples,
            grid_points,
            noise_vectors,
        }
    }

    pub fn bbox(&self) -> picogk::BBox3 {
        self.bbox
    }

    /// Tri-linear interpolation of the field at `pt`.
    pub fn get_data(&self, pt: Vector3<f32>) -> Vector3<f32> {
        let min = self.bbox.min();
        let max = self.bbox.max();

        // Restrict point to the bounding box (C# `float.Clamp`).
        let x = pt.x.clamp(min.x, max.x);
        let y = pt.y.clamp(min.y, max.y);
        let z = pt.z.clamp(min.z, max.z);

        let size = self.bbox.size();
        let dx = size.x / self.x_samples.max(1) as f32;
        let dy = size.y / self.y_samples.max(1) as f32;
        let dz = size.z / self.z_samples.max(1) as f32;

        let lower_x =
            (((x - min.x) / dx) as i32).clamp(0, self.x_samples.saturating_sub(1) as i32) as u32;
        let lower_y =
            (((y - min.y) / dy) as i32).clamp(0, self.y_samples.saturating_sub(1) as i32) as u32;
        let lower_z =
            (((z - min.z) / dz) as i32).clamp(0, self.z_samples.saturating_sub(1) as i32) as u32;
        let upper_x = lower_x + 1;
        let upper_y = lower_y + 1;
        let upper_z = lower_z + 1;

        let p000 =
            self.grid_points[index(lower_x, lower_y, lower_z, self.y_samples, self.z_samples)];
        let d000 =
            self.noise_vectors[index(lower_x, lower_y, lower_z, self.y_samples, self.z_samples)];
        let d100 =
            self.noise_vectors[index(upper_x, lower_y, lower_z, self.y_samples, self.z_samples)];
        let d110 =
            self.noise_vectors[index(upper_x, upper_y, lower_z, self.y_samples, self.z_samples)];
        let d010 =
            self.noise_vectors[index(lower_x, upper_y, lower_z, self.y_samples, self.z_samples)];
        let d001 =
            self.noise_vectors[index(lower_x, lower_y, upper_z, self.y_samples, self.z_samples)];
        let d101 =
            self.noise_vectors[index(upper_x, lower_y, upper_z, self.y_samples, self.z_samples)];
        let d111 =
            self.noise_vectors[index(upper_x, upper_y, upper_z, self.y_samples, self.z_samples)];
        let d011 =
            self.noise_vectors[index(lower_x, upper_y, upper_z, self.y_samples, self.z_samples)];

        let x_ratio = ((x - p000.x) / dx).clamp(0.0, 1.0);
        let y_ratio = ((y - p000.y) / dy).clamp(0.0, 1.0);
        let z_ratio = ((z - p000.z) / dz).clamp(0.0, 1.0);

        // Trilinear interpolation (matches C# step-by-step implementation).
        let d00 = lerp(d000, d100, x_ratio);
        let d10 = lerp(d010, d110, x_ratio);
        let d01 = lerp(d001, d101, x_ratio);
        let d11 = lerp(d011, d111, x_ratio);
        let d0 = lerp(d00, d10, y_ratio);
        let d1 = lerp(d01, d11, y_ratio);
        lerp(d0, d1, z_ratio)
    }
}

fn lerp(a: Vector3<f32>, b: Vector3<f32>, t: f32) -> Vector3<f32> {
    a + t * (b - a)
}

fn index(x: u32, y: u32, z: u32, y_samples: u32, z_samples: u32) -> usize {
    let count_z = (z_samples + 1) as usize;
    let count_y = (y_samples + 1) as usize;
    (x as usize) * count_y * count_z + (y as usize) * count_z + (z as usize)
}
