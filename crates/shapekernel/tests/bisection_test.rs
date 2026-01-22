use shapekernel::utils::{Bisection, BisectionError};

#[test]
fn bisection_finds_root() {
    // Solve x^2 = 2 on [0, 2].
    let mut bis = Bisection::new(|x| x * x, 0.0, 2.0, 2.0, 1e-5, 500);
    let x = bis.find_optimal_input().unwrap();
    assert!((x - 2.0_f32.sqrt()).abs() < 1e-3);
    assert!(bis.iterations() > 0);
}

#[test]
fn bisection_rejects_invalid_limits() {
    // x^2 - 2 has the same sign on [2, 3].
    let mut bis = Bisection::new(|x| x * x, 2.0, 3.0, 2.0, 1e-5, 50);
    assert_eq!(
        bis.find_optimal_input().unwrap_err(),
        BisectionError::NoValidLimits
    );
}
