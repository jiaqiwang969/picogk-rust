use nalgebra::Vector3;
use picogk::ImageGrayScale;
use shapekernel::modulations::{
    LineModulation, LineModulationCoord, SurfaceModulation, SurfaceModulationLine,
};

#[test]
fn line_modulation_discrete_points_interpolates_and_clamps() {
    // X is the independent axis (0..1), Y is the value.
    let points = vec![Vector3::new(0.2, 10.0, 0.0), Vector3::new(0.6, 20.0, 0.0)];
    let m = LineModulation::from_discrete_points(
        points,
        LineModulationCoord::Y,
        LineModulationCoord::X,
    );

    assert!((m.get(0.0) - 10.0).abs() < 1e-6);
    assert!((m.get(1.0) - 20.0).abs() < 1e-6);

    // Midpoint between x=0.2 and x=0.6 gives 15.
    assert!((m.get(0.4) - 15.0).abs() < 1e-6);

    // Clamp outside [0, 1].
    assert!((m.get(-1.0) - 10.0).abs() < 1e-6);
    assert!((m.get(2.0) - 20.0).abs() < 1e-6);
}

#[test]
fn surface_modulation_from_line_uses_selected_dimension() {
    let line = LineModulation::new_func(|r| 100.0 * r);
    let s_first = SurfaceModulation::from_line(line.clone(), SurfaceModulationLine::First);
    let s_second = SurfaceModulation::from_line(line, SurfaceModulationLine::Second);

    assert!((s_first.get(0.25, 0.9) - 25.0).abs() < 1e-6);
    assert!((s_second.get(0.25, 0.9) - 90.0).abs() < 1e-6);
}

#[test]
fn surface_modulation_from_image_matches_csharp_mapping() {
    // width=3 => x_range=2, height=2 => y_range=1
    // x = round(x_range - phi*x_range)
    // y = round(lr*y_range)
    let mut img = ImageGrayScale::new(3, 2);
    // y=0 row
    img.set_value(0, 0, 0.0);
    img.set_value(1, 0, 0.1);
    img.set_value(2, 0, 0.2);
    // y=1 row
    img.set_value(0, 1, 1.0);
    img.set_value(1, 1, 1.1);
    img.set_value(2, 1, 1.2);

    let s = SurfaceModulation::from_image(img, |g| g);

    // phi=0 => x=2 (mirrored), lr=0 => y=0
    assert!((s.get(0.0, 0.0) - 0.2).abs() < 1e-6);
    // phi=1 => x=0, lr=1 => y=1
    assert!((s.get(1.0, 1.0) - 1.0).abs() < 1e-6);
    // phi=0.5 => x=1, lr=0 => y=0
    assert!((s.get(0.5, 0.0) - 0.1).abs() < 1e-6);

    // Clamp inputs
    assert!((s.get(-1.0, 2.0) - 1.2).abs() < 1e-6);
}
