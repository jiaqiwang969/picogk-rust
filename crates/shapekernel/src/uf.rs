//! Useful formulas (ported from C# `Uf`).

use crate::splines::ControlPointSpline;
use nalgebra::Vector3;
use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::Duration;

/// Pause program execution for the given number of seconds.
pub fn wait(seconds: f32) {
    if seconds <= 0.0 {
        return;
    }
    std::thread::sleep(Duration::from_millis((1000.0 * seconds) as u64));
}

fn trans_fixed_spline() -> &'static ControlPointSpline {
    static SPLINE: OnceLock<ControlPointSpline> = OnceLock::new();
    SPLINE.get_or_init(|| {
        let control_points = vec![
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(0.0, 0.0, 0.5),
            Vector3::new(1.0, 0.0, 0.5),
            Vector3::new(1.0, 0.0, 1.0),
        ];
        ControlPointSpline::new(control_points)
    })
}

/// Smoothly interpolate between two values; start/end are fixed.
///
/// Ported from `Uf.fTransFixed` (uses a pre-defined open B-spline internally).
pub fn trans_fixed(value1: f32, value2: f32, s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    let pt = trans_fixed_spline().point_at(s);
    let ratio = pt.x;
    value1 + ratio * (value2 - value1)
}

/// Vector version of `trans_fixed`.
pub fn vec_trans_fixed(pt1: Vector3<f32>, pt2: Vector3<f32>, s: f32) -> Vector3<f32> {
    Vector3::new(
        trans_fixed(pt1.x, pt2.x, s),
        trans_fixed(pt1.y, pt2.y, s),
        trans_fixed(pt1.z, pt2.z, s),
    )
}

fn normalized_tanh(s: f32, transition_s: f32, smooth: f32) -> f32 {
    0.5 + 0.5 * ((s - transition_s) / smooth).tanh()
}

/// Smooth tanh-based interpolation between two values around a transition point.
///
/// Ported from `Uf.fTransSmooth`.
pub fn trans_smooth(value1: f32, value2: f32, s: f32, transition_s: f32, smooth: f32) -> f32 {
    if smooth.abs() <= f32::EPSILON {
        return if s < transition_s { value1 } else { value2 };
    }
    let t = normalized_tanh(s, transition_s, smooth);
    value1 * (1.0 - t) + value2 * t
}

/// Vector version of `trans_smooth`.
pub fn vec_trans_smooth(
    pt1: Vector3<f32>,
    pt2: Vector3<f32>,
    s: f32,
    transition_s: f32,
    smooth: f32,
) -> Vector3<f32> {
    pt1 * (1.0 - normalized_tanh(s, transition_s, smooth))
        + pt2 * normalized_tanh(s, transition_s, smooth)
}

// C#-style aliases (keep migration friction low).
pub fn f_trans_fixed(value1: f32, value2: f32, s: f32) -> f32 {
    trans_fixed(value1, value2, s)
}

pub fn f_trans_smooth(value1: f32, value2: f32, s: f32, transition_s: f32, smooth: f32) -> f32 {
    trans_smooth(value1, value2, s, transition_s, smooth)
}

/// Simple RNG used by `Uf` for C#-style helpers.
///
/// We avoid pulling a full RNG dependency; this is good enough for utility sampling.
#[derive(Debug, Clone)]
pub struct UfRandom {
    state: u64,
}

impl UfRandom {
    /// Create a reproducible RNG from a seed.
    pub fn seeded(seed: u64) -> Self {
        // SplitMix-like seeding to avoid trivial seeds.
        let mut s = seed.wrapping_add(0x9E3779B97F4A7C15);
        s = s ^ (s >> 30);
        s = s.wrapping_mul(0xBF58476D1CE4E5B9);
        s = s ^ (s >> 27);
        s = s.wrapping_mul(0x94D049BB133111EB);
        s = s ^ (s >> 31);
        Self { state: s }
    }

    /// Best-effort non-deterministic RNG seeded from system time.
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Self::seeded(seed)
    }

    fn next_u32(&mut self) -> u32 {
        // LCG (constants from Numerical Recipes). We only need stable, quick uniform samples.
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.state >> 32) as u32
    }

    /// Uniform float in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / (u32::MAX as f32 + 1.0)
    }

    /// Uniform double in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        self.next_u32() as f64 / (u32::MAX as f64 + 1.0)
    }
}

impl Default for UfRandom {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static DEFAULT_RNG: RefCell<UfRandom> = RefCell::new(UfRandom::new());
}

/// Random sample from a Gaussian distribution (Box-Muller).
///
/// Ported from C# `Uf.fGetRandomGaussian` (non-reproducible overload).
pub fn random_gaussian(mean: f32, std_dev: f32) -> f32 {
    DEFAULT_RNG.with(|rng| random_gaussian_with_rng(mean, std_dev, &mut rng.borrow_mut()))
}

/// Random sample from a Gaussian distribution (Box-Muller), using a caller-provided RNG.
///
/// Ported from C# `Uf.fGetRandomGaussian(mean, std, Random)`.
pub fn random_gaussian_with_rng(mean: f32, std_dev: f32, rng: &mut UfRandom) -> f32 {
    // https://gist.github.com/tansey/1444070 (Box-Muller).
    let x1 = 1.0 - rng.next_f64();
    let x2 = 1.0 - rng.next_f64();
    let y1 = (-2.0 * x1.ln()).sqrt() * (2.0 * std::f64::consts::PI * x2).cos();
    (y1 as f32) * std_dev + mean
}

/// Random sample from a uniform linear distribution, non-reproducible overload.
pub fn random_linear(min: f32, max: f32) -> f32 {
    DEFAULT_RNG.with(|rng| random_linear_with_rng(min, max, &mut rng.borrow_mut()))
}

/// Random sample from a uniform linear distribution using a caller-provided RNG.
pub fn random_linear_with_rng(min: f32, max: f32, rng: &mut UfRandom) -> f32 {
    min + (max - min) * rng.next_f32()
}

/// Random boolean value (p=0.5), non-reproducible overload.
pub fn random_bool() -> bool {
    DEFAULT_RNG.with(|rng| random_bool_with_rng(&mut rng.borrow_mut()))
}

/// Random boolean value (p=0.5) using a caller-provided RNG.
pub fn random_bool_with_rng(rng: &mut UfRandom) -> bool {
    rng.next_f32() > 0.5
}

/// Distribute points within a 2D outer radius according to the Fibonacci sequence.
///
/// Ported from C# `Uf.aGetFibonacciCirlePoints`.
pub fn fibonacci_circle_points(outer_radius: f32, samples: u32) -> Vec<Vector3<f32>> {
    let mut points = Vec::with_capacity(samples as usize);
    if samples == 0 {
        return points;
    }
    for i in 0..samples {
        let k = i as f32 + 0.5;
        let r = (k / samples as f32).sqrt();
        let phi = std::f32::consts::PI * (1.0 + 5.0_f32.sqrt()) * k;
        let x = r * outer_radius * phi.cos();
        let y = r * outer_radius * phi.sin();
        points.push(Vector3::new(x, y, 0.0));
    }
    points
}

/// Distribute points on the surface of a 3D sphere according to the Fibonacci sequence.
///
/// Ported from C# `Uf.aGetFibonacciSpherePoints`.
pub fn fibonacci_sphere_points(outer_radius: f32, samples: u32) -> Vec<Vector3<f32>> {
    let mut points = Vec::with_capacity(samples as usize);
    if samples == 0 {
        return points;
    }
    for i in 0..samples {
        let k = i as f32 + 0.5;
        let phi = (1.0 - 2.0 * k / samples as f32).acos();
        let theta = std::f32::consts::PI * (1.0 + 5.0_f32.sqrt()) * k;
        let x = outer_radius * theta.cos() * phi.sin();
        let y = outer_radius * theta.sin() * phi.sin();
        let z = outer_radius * phi.cos();
        points.push(Vector3::new(x, y, z));
    }
    points
}

/// Regular polygon presets (ported from C# `Uf.EPolygon`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Polygon {
    Hex,
    Quad,
    Tri,
}

/// Supershape presets (ported from C# `Uf.ESuperShape`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuperShape {
    Round,
    Hex,
    Quad,
    Tri,
}

/// Radius at a given polar angle of a regular polygon with `m` corners.
///
/// Ported from C# `Uf.fGetPolygonRadius(phi, nM)`.
pub fn polygon_radius(phi: f32, m: u32) -> f32 {
    if m < 3 {
        return 1.0;
    }
    let period = 2.0 * std::f32::consts::PI / m as f32;
    let d_phi = phi.rem_euclid(period);
    (std::f32::consts::PI / m as f32).cos() / (d_phi - std::f32::consts::PI / m as f32).cos()
}

/// Polygon radius for a preset polygon shape.
pub fn polygon_radius_preset(phi: f32, polygon: Polygon) -> f32 {
    match polygon {
        Polygon::Hex => polygon_radius(phi, 6),
        Polygon::Quad => polygon_radius(phi, 4),
        Polygon::Tri => polygon_radius(phi, 3),
    }
}

/// Radius at a given polar angle of a supershape (superformula) from custom parameters.
///
/// Ported from C# `Uf.fGetSuperShapeRadius(phi, m, n1, n2, n3)`.
pub fn super_shape_radius(phi: f32, m: f32, n1: f32, n2: f32, n3: f32) -> f32 {
    if n1 == 0.0 {
        return 0.0;
    }
    let a = (0.25 * m * phi).cos().abs().powf(n2);
    let b = (0.25 * m * phi).sin().abs().powf(n3);
    (a + b).powf(-(1.0 / n1))
}

/// Supershape radius for a preset supershape.
pub fn super_shape_radius_preset(phi: f32, shape: SuperShape) -> f32 {
    match shape {
        SuperShape::Hex => super_shape_radius(phi, 6.0, 2.0, 1.2, 1.2),
        SuperShape::Quad => super_shape_radius(phi, 4.0, 20.0, 15.0, 15.0),
        SuperShape::Tri => super_shape_radius(phi, 3.0, 3.0, 4.0, 4.0),
        SuperShape::Round => 1.0,
    }
}

// C#-style aliases (keep migration friction low).
pub type EPolygon = Polygon;
pub type ESuperShape = SuperShape;

pub fn f_get_random_gaussian(mean: f32, std_dev: f32) -> f32 {
    random_gaussian(mean, std_dev)
}

pub fn f_get_random_gaussian_seeded(mean: f32, std_dev: f32, rng: &mut UfRandom) -> f32 {
    random_gaussian_with_rng(mean, std_dev, rng)
}

pub fn f_get_random_linear(min: f32, max: f32) -> f32 {
    random_linear(min, max)
}

pub fn f_get_random_linear_seeded(min: f32, max: f32, rng: &mut UfRandom) -> f32 {
    random_linear_with_rng(min, max, rng)
}

pub fn b_get_random_bool() -> bool {
    random_bool()
}

pub fn b_get_random_bool_seeded(rng: &mut UfRandom) -> bool {
    random_bool_with_rng(rng)
}

pub fn a_get_fibonacci_circle_points(outer_radius: f32, samples: u32) -> Vec<Vector3<f32>> {
    fibonacci_circle_points(outer_radius, samples)
}

pub fn a_get_fibonacci_sphere_points(outer_radius: f32, samples: u32) -> Vec<Vector3<f32>> {
    fibonacci_sphere_points(outer_radius, samples)
}

pub fn f_get_polygon_radius(phi: f32, m: u32) -> f32 {
    polygon_radius(phi, m)
}

pub fn f_get_polygon_radius_preset(phi: f32, polygon: Polygon) -> f32 {
    polygon_radius_preset(phi, polygon)
}

pub fn f_get_super_shape_radius(phi: f32, m: f32, n1: f32, n2: f32, n3: f32) -> f32 {
    super_shape_radius(phi, m, n1, n2, n3)
}

pub fn f_get_super_shape_radius_preset(phi: f32, shape: SuperShape) -> f32 {
    super_shape_radius_preset(phi, shape)
}
