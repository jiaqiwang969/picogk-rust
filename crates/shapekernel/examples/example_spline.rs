use nalgebra::Vector3;
use picogk::Library;
use shapekernel::prelude::*;

/// Port of `LEAP71_ShapeKernel/Examples/ExampleSpline.cs`.
fn main() -> picogk::Result<()> {
    let _lib = Library::init(0.5)?;
    std::fs::create_dir_all("output")?;

    let control_points = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 40.0, 0.0),
        Vector3::new(0.0, 50.0, 20.0),
        Vector3::new(0.0, 60.0, 60.0),
    ];

    let spline = ControlPointSpline::new(control_points);
    let points = spline.points(500);

    let mut lattice = picogk::Lattice::new()?;
    let beam = 1.0;
    for i in 1..points.len() {
        lattice.add_beam(points[i - 1], points[i], beam, beam);
    }

    let vox = picogk::Voxels::from_lattice(&lattice)?;
    vox.as_mesh()?.save_stl("output/example_spline.stl")?;
    Ok(())
}
