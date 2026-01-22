#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{Library, Mesh};
use shapekernel::{LocalFrame, Measure};

#[test]
fn triangle_area_is_correct() {
    let a = Vector3::new(0.0, 0.0, 0.0);
    let b = Vector3::new(1.0, 0.0, 0.0);
    let c = Vector3::new(0.0, 1.0, 0.0);
    let area = Measure::triangle_area_mm2(a, b, c);
    assert!((area - 0.5).abs() < 1e-6);
}

#[test]
fn surface_area_from_mesh_sums_triangle_areas() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    let mut mesh = Mesh::new()?;
    mesh.add_triangle_vertices(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
    );
    let area = Measure::surface_area_mm2_from_mesh(&mesh)?;
    assert!((area - 0.5).abs() < 1e-6);
    Ok(())
}

#[test]
fn centre_of_gravity_matches_sphere_center_within_voxel_tolerance() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    let center = Vector3::new(10.0, -5.0, 3.0);
    let radius = 20.0;
    let vox = picogk::Voxels::sphere(center, radius)?;

    let cog = Measure::centre_of_gravity_mm(&vox)?;
    let err = (cog - center).norm();
    // CoG is computed from a voxel-resolution sampling of the signed-distance field;
    // allow ~2 voxels of tolerance.
    assert!(err < 2.0 * Library::voxel_size_mm());
    Ok(())
}

#[test]
fn moment_of_inertia_sphere_is_roughly_isotropic() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    let center = Vector3::new(-12.0, 7.0, 5.0);
    let radius = 15.0;
    let density = 1000.0; // kg/m^3 (water)
    let vox = picogk::Voxels::sphere(center, radius)?;

    let frame = LocalFrame::with_zx(center, Vector3::z(), Vector3::x());
    let tensor = Measure::moment_of_inertia_tensor_kg_mm2(&vox, &frame, density)?;

    let ixx = tensor[(0, 0)];
    let iyy = tensor[(1, 1)];
    let izz = tensor[(2, 2)];

    // Off-diagonal terms should be small for a symmetric object around its center.
    let off = tensor[(0, 1)].abs() + tensor[(0, 2)].abs() + tensor[(1, 2)].abs();
    assert!(off < 0.05 * (ixx + iyy + izz));

    // Diagonal terms should be similar.
    let mean = (ixx + iyy + izz) / 3.0;
    assert!((ixx - mean).abs() / mean < 0.25);
    assert!((iyy - mean).abs() / mean < 0.25);
    assert!((izz - mean).abs() / mean < 0.25);

    // Compare magnitude against analytic inertia (I = 2/5 * m * r^2) using an
    // "equivalent radius" derived from the measured volume (voxelization changes the effective radius).
    let volume_mm3 = Measure::volume_mm3(&vox) as f64;
    let mass_kg = density as f64 * volume_mm3 / 1e9;
    let r_eq = (3.0 * volume_mm3 / (4.0 * std::f64::consts::PI)).powf(1.0 / 3.0);
    let analytic = 0.4 * mass_kg * r_eq * r_eq;
    let rel = (ixx - analytic).abs() / analytic;
    assert!(rel < 0.1);

    Ok(())
}
