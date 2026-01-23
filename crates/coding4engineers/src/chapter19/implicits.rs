// SPDX-License-Identifier: CC0-1.0
//
// Port of `Coding4Engineers/code/chapter_19/chapter_19.cs`.

use nalgebra::Vector3;
use picogk::{BBox3, Implicit, Lattice, Result, Voxels};

pub struct ImplicitSphere {
    radius: f32,
}

impl ImplicitSphere {
    pub fn new(radius: f32) -> Self {
        Self { radius }
    }
}

impl Implicit for ImplicitSphere {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        point.norm() - self.radius
    }

    fn bounds(&self) -> Option<BBox3> {
        let r = self.radius;
        Some(BBox3::new(Vector3::new(-r, -r, -r), Vector3::new(r, r, r)))
    }
}

pub struct ImplicitGyroid {
    unit_size: f32,
    thickness: f32,
}

impl ImplicitGyroid {
    pub fn new(unit_size: f32, thickness: f32) -> Self {
        Self {
            unit_size,
            thickness,
        }
    }
}

impl Implicit for ImplicitGyroid {
    fn signed_distance(&self, point: Vector3<f32>) -> f32 {
        let k = 2.0 * std::f32::consts::PI / self.unit_size;
        let sx = k * point.x;
        let sy = k * point.y;
        let sz = k * point.z;

        // Gyroid implicit: sin(x)cos(y) + sin(y)cos(z) + sin(z)cos(x)
        let f = sx.sin() * sy.cos() + sy.sin() * sz.cos() + sz.sin() * sx.cos();
        f.abs() - (self.thickness * 0.5)
    }
}

pub fn build_chapter_19_sphere_voxels(radius_mm: f32) -> Result<Voxels> {
    let sphere = ImplicitSphere::new(radius_mm);
    Voxels::from_implicit(&sphere)
}

pub fn build_chapter_19_gyroid_voxels() -> Result<Voxels> {
    // Reproduce the C# demo:
    // - start with a thick lattice beam,
    // - shell it via offset difference,
    // - intersect the inner volume with a gyroid,
    // - then union back to the shell.
    let mut lat = Lattice::new()?;
    lat.add_beam(Vector3::zeros(), Vector3::new(6.0, 0.0, 8.0), 2.0, 6.0);

    let mut vox = Voxels::from_lattice(&lat)?;
    let mut vox_smaller = vox.vox_offset(-0.3)?;
    vox.bool_subtract(&vox_smaller);

    let gyroid = ImplicitGyroid::new(2.0, 0.5);
    vox_smaller.intersect_implicit(&gyroid)?;

    vox.bool_add(&vox_smaller);
    Ok(vox)
}
