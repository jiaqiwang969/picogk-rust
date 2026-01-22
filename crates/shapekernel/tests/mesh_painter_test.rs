#![cfg(not(feature = "no-native"))]

use nalgebra::Vector3;
use picogk::{ColorFloat, Library, Mesh};
use shapekernel::visualizations::{LinearColorScale2D, MeshPainter};

#[test]
fn mesh_painter_splits_by_overhang_angle() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;

    let mut mesh = Mesh::new()?;
    // Vertical triangle (normal ~ +/-X) => overhang angle ~ 0.
    mesh.add_triangle_vertices(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
    );
    // Horizontal triangle (normal ~ +/-Z) => overhang angle ~ 90.
    mesh.add_triangle_vertices(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
    );

    let scale = LinearColorScale2D::new(
        ColorFloat::gray(0.0, 1.0),
        ColorFloat::gray(1.0, 1.0),
        0.0,
        90.0,
    );
    let classes = 10;
    let parts = MeshPainter::split_overhang_angle(&mesh, &scale, false, classes)?;

    assert_eq!(parts.len(), classes);
    assert_eq!(mesh.triangle_count(), 2);

    let total: usize = parts.iter().map(|(m, _)| m.triangle_count()).sum();
    assert_eq!(total, 2);

    assert_eq!(parts[0].0.triangle_count(), 1);
    assert_eq!(parts[classes - 1].0.triangle_count(), 1);
    Ok(())
}
