use nalgebra::Vector3;
use shapekernel::splines::{
    ControlPointSurface, CylindricalControlSpline, CylindricalDirection, Spline, SurfaceEnds,
    TangentialControlSpline,
};

fn assert_vec3_near(a: Vector3<f32>, b: Vector3<f32>, eps: f32) {
    let d = (a - b).norm();
    assert!(d <= eps, "distance {d} > {eps}; a={a:?} b={b:?}");
}

#[test]
fn tangential_control_spline_hits_endpoints() {
    let start = Vector3::new(0.0, 0.0, 0.0);
    let end = Vector3::new(0.0, 10.0, 0.0);
    let start_dir = Vector3::y();
    let end_dir = Vector3::y();

    let s = TangentialControlSpline::new(start, end, start_dir, end_dir);
    assert_vec3_near(s.point_at(0.0), start, 1e-5);
    assert_vec3_near(s.point_at(1.0), end, 1e-5);
}

#[test]
fn cylindrical_control_spline_hits_endpoints() {
    let start = Vector3::new(10.0, 0.0, 0.0);
    let mut s = CylindricalControlSpline::new(start);
    s.add_relative_step(CylindricalDirection::Radial, 5.0);
    s.add_relative_step(CylindricalDirection::Tangential, 10.0);
    s.add_absolute_step(CylindricalDirection::Z, 20.0);

    let end = *s.control_points().last().unwrap();
    assert_vec3_near(s.point_at(0.0), start, 1e-5);
    assert_vec3_near(s.point_at(1.0), end, 1e-5);
}

#[test]
fn control_point_surface_hits_corners_open() {
    // 3x3 planar grid, degree 2 => open/clamped surface should interpolate corners.
    let mut grid = Vec::new();
    for u in 0..3 {
        let mut row = Vec::new();
        for v in 0..3 {
            row.push(Vector3::new(u as f32, v as f32, 0.0));
        }
        grid.push(row);
    }

    let s = ControlPointSurface::new_with_options(grid, 2, 2, SurfaceEnds::Open, SurfaceEnds::Open);
    assert_vec3_near(s.point_at(0.0, 0.0), Vector3::new(0.0, 0.0, 0.0), 1e-5);
    assert_vec3_near(s.point_at(1.0, 1.0), Vector3::new(2.0, 2.0, 0.0), 1e-5);
}
