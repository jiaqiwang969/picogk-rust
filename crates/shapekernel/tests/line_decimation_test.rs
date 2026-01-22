use nalgebra::Vector3;
use shapekernel::utils::LineDecimation;

#[test]
fn line_decimation_removes_colinear_points() {
    let pts = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(2.0, 0.0, 0.0),
        Vector3::new(3.0, 0.0, 0.0),
    ];
    let d = LineDecimation::new(pts, 0.0);
    assert_eq!(d.decimated_points().len(), 2);
}

#[test]
fn line_decimation_keeps_bend_when_error_small() {
    let pts = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 1.0, 0.0),
        Vector3::new(2.0, 0.0, 0.0),
    ];
    let d_small = LineDecimation::new(pts.clone(), 0.1);
    assert_eq!(d_small.decimated_points().len(), 3);

    let d_large = LineDecimation::new(pts, 2.0);
    assert_eq!(d_large.decimated_points().len(), 2);
}
