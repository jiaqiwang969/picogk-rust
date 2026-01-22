use shapekernel::Uf;

#[test]
fn uf_random_is_reproducible_for_same_seed() {
    let mut a = Uf::UfRandom::seeded(123);
    let mut b = Uf::UfRandom::seeded(123);
    for _ in 0..32 {
        assert!((a.next_f32() - b.next_f32()).abs() < f32::EPSILON);
    }
}

#[test]
fn uf_random_gaussian_is_reproducible_with_seeded_rng() {
    let mut a = Uf::UfRandom::seeded(42);
    let mut b = Uf::UfRandom::seeded(42);
    for _ in 0..16 {
        let va = Uf::random_gaussian_with_rng(1.0, 2.0, &mut a);
        let vb = Uf::random_gaussian_with_rng(1.0, 2.0, &mut b);
        assert!((va - vb).abs() < 1e-6);
    }
}

#[test]
fn fibonacci_circle_points_stay_within_radius() {
    let r = 10.0;
    let pts = Uf::fibonacci_circle_points(r, 100);
    assert_eq!(pts.len(), 100);
    for p in pts {
        assert!(p.z.abs() < 1e-6);
        assert!(p.xy().norm() <= r + 1e-4);
    }
}

#[test]
fn fibonacci_sphere_points_have_expected_radius() {
    let r = 10.0;
    let pts = Uf::fibonacci_sphere_points(r, 200);
    assert_eq!(pts.len(), 200);
    for p in pts {
        assert!((p.norm() - r).abs() < 1e-3);
    }
}

#[test]
fn polygon_radius_matches_known_values() {
    let phi0 = 0.0;
    assert!((Uf::polygon_radius(phi0, 6) - 1.0).abs() < 1e-6);
    assert!((Uf::polygon_radius(phi0, 4) - 1.0).abs() < 1e-6);
    assert!((Uf::polygon_radius(phi0, 3) - 1.0).abs() < 1e-6);

    // For a square, the minimum radius occurs at pi/4.
    let phi = std::f32::consts::PI / 4.0;
    let expected = (std::f32::consts::PI / 4.0).cos(); // sqrt(2)/2
    assert!((Uf::polygon_radius(phi, 4) - expected).abs() < 1e-6);
}

#[test]
fn super_shape_preset_round_is_one() {
    let phi = 1.2345;
    assert!((Uf::super_shape_radius_preset(phi, Uf::SuperShape::Round) - 1.0).abs() < 1e-6);
}

#[test]
fn super_shape_custom_matches_trivial_phi_zero() {
    // At phi=0, cos(...) = 1 and sin(...) = 0, so radius should be 1 for many parameter sets.
    let r = Uf::super_shape_radius(0.0, 6.0, 2.0, 1.2, 1.2);
    assert!((r - 1.0).abs() < 1e-6);
}
