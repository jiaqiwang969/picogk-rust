//! Measurement utilities (ported from C# `Measure`).

use nalgebra::{Matrix3, Vector3};

use crate::utils::vec_operations;
use crate::LocalFrame;

pub struct Measure;

impl Measure {
    /// Volume in mm^3 (wrapper around PicoGK voxel properties).
    pub fn volume_mm3(voxels: &picogk::Voxels) -> f32 {
        voxels.calculate_properties().0
    }

    /// Surface area in mm^2 of a voxel field (via marching cubes mesh).
    pub fn surface_area_mm2_from_voxels(voxels: &picogk::Voxels) -> picogk::Result<f32> {
        let mesh = voxels.as_mesh()?;
        Self::surface_area_mm2_from_mesh(&mesh)
    }

    /// Surface area in mm^2 of a triangle mesh.
    pub fn surface_area_mm2_from_mesh(mesh: &picogk::Mesh) -> picogk::Result<f32> {
        let mut area = 0.0f32;
        for i in 0..mesh.triangle_count() {
            let (a, b, c) = mesh.get_triangle_vertices(i)?;
            area += Self::triangle_area_mm2(a, b, c);
        }
        Ok(area)
    }

    /// Area in mm^2 of a single triangle.
    pub fn triangle_area_mm2(a: Vector3<f32>, b: Vector3<f32>, c: Vector3<f32>) -> f32 {
        0.5 * (b - a).cross(&(c - a)).norm()
    }

    /// Centre of gravity in mm.
    ///
    /// Ported from C# `Measure.vecGetCentreOfGravity`.
    ///
    /// Notes:
    /// - Uses the signed-distance field (ScalarField) generated from voxels and iterates
    ///   a dense slice representation to include inactive "tile" values (OpenVDB SDFs are sparse).
    pub fn centre_of_gravity_mm(voxels: &picogk::Voxels) -> picogk::Result<Vector3<f32>> {
        if picogk::Library::voxel_size_mm() <= 0.0 {
            return Err(picogk::Error::InvalidParameter(
                "PicoGK Library must be initialized before calling Measure::centre_of_gravity_mm"
                    .to_string(),
            ));
        }

        let sd_field = picogk::ScalarField::from_voxels(voxels)?;
        let dims = sd_field.voxel_dimensions();
        let width = dims.size.x.max(0) as usize;
        let height = dims.size.y.max(0) as usize;
        let depth = dims.size.z.max(0);
        if width == 0 || height == 0 || depth == 0 {
            return Err(picogk::Error::OperationFailed(
                "ScalarField has zero dimensions".to_string(),
            ));
        }

        let origin = dims.origin;
        let mut sum = Vector3::zeros();
        let mut count = 0u64;

        for z in 0..depth {
            let slice = sd_field.get_slice(z)?;
            for y in 0..height {
                for x in 0..width {
                    let v = slice[y * width + x];
                    if !v.is_finite() || v >= 0.0 {
                        continue;
                    }

                    let voxel_coord = Vector3::new(
                        (origin.x + x as i32) as f32,
                        (origin.y + y as i32) as f32,
                        (origin.z + z) as f32,
                    );
                    let pt_mm = picogk::Library::voxels_to_mm(voxel_coord);
                    sum += pt_mm;
                    count += 1;
                }
            }
        }

        if count == 0 {
            return Err(picogk::Error::OperationFailed(
                "No inside voxels found while computing centre of gravity".to_string(),
            ));
        }

        Ok(sum / (count as f32))
    }

    /// Moment of inertia tensor of a voxel field with respect to a reference frame.
    ///
    /// Units:
    /// - `density_kg_m3`: kg / m^3
    /// - Output tensor: kg * mm^2
    ///
    /// Ported from C# `Measure.matGetMomentOfInertia`.
    pub fn moment_of_inertia_tensor_kg_mm2(
        voxels: &picogk::Voxels,
        reference_frame: &LocalFrame,
        density_kg_m3: f32,
    ) -> picogk::Result<Matrix3<f64>> {
        if density_kg_m3 <= 0.0 {
            return Err(picogk::Error::InvalidParameter(
                "density_kg_m3 must be positive".to_string(),
            ));
        }

        if picogk::Library::voxel_size_mm() <= 0.0 {
            return Err(picogk::Error::InvalidParameter(
                "PicoGK Library must be initialized before calling Measure::moment_of_inertia_tensor_kg_mm2"
                    .to_string(),
            ));
        }

        let sd_field = picogk::ScalarField::from_voxels(voxels)?;
        let dims = sd_field.voxel_dimensions();
        let width = dims.size.x.max(0) as usize;
        let height = dims.size.y.max(0) as usize;
        let depth = dims.size.z.max(0);
        if width == 0 || height == 0 || depth == 0 {
            return Err(picogk::Error::OperationFailed(
                "ScalarField has zero dimensions".to_string(),
            ));
        }

        let origin = dims.origin;
        let volume_mm3 = voxels.calculate_properties().0;

        // Accumulate the inertia matrix assuming unit mass per inside voxel; scale by the
        // real mass per voxel afterwards (keeps it single-pass).
        let mut inside_count = 0u64;
        let mut tensor_unit = Matrix3::<f64>::zeros();

        for z in 0..depth {
            let slice = sd_field.get_slice(z)?;
            for y in 0..height {
                for x in 0..width {
                    let v = slice[y * width + x];
                    if !v.is_finite() || v >= 0.0 {
                        continue;
                    }

                    inside_count += 1;
                    let voxel_coord = Vector3::new(
                        (origin.x + x as i32) as f32,
                        (origin.y + y as i32) as f32,
                        (origin.z + z) as f32,
                    );
                    let pt_mm = picogk::Library::voxels_to_mm(voxel_coord);
                    tensor_unit += Self::point_mass_inertia_kg_mm2(pt_mm, reference_frame, 1.0);
                }
            }
        }

        if inside_count == 0 {
            return Err(picogk::Error::OperationFailed(
                "No inside voxels found while computing inertia tensor".to_string(),
            ));
        }

        // Total mass in kg from density (kg/m3) and volume (mm3 -> m3).
        let total_mass_kg = density_kg_m3 as f64 * (volume_mm3 as f64) / 1e9;
        let mass_per_voxel_kg = total_mass_kg / inside_count as f64;

        Ok(tensor_unit * mass_per_voxel_kg)
    }

    fn point_mass_inertia_kg_mm2(
        point_world: Vector3<f32>,
        reference_frame: &LocalFrame,
        mass_kg: f64,
    ) -> Matrix3<f64> {
        let rel = vec_operations::express_point_in_frame(reference_frame, point_world);
        let x = rel.x as f64;
        let y = rel.y as f64;
        let z = rel.z as f64;

        let ixx = mass_kg * (y * y + z * z);
        let iyy = mass_kg * (x * x + z * z);
        let izz = mass_kg * (x * x + y * y);
        let ixy = -mass_kg * (x * y);
        let ixz = -mass_kg * (x * z);
        let iyz = -mass_kg * (y * z);

        Matrix3::new(ixx, ixy, ixz, ixy, iyy, iyz, ixz, iyz, izz)
    }
}
