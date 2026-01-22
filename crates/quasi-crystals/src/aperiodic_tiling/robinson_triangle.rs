use nalgebra::Vector3;

/// Triangle element used by Penrose rhombic tiles.
///
/// Naming follows the upstream C# implementation:
/// - `a` and `c` form the base
/// - `b` forms the tip
#[derive(Debug, Clone, Copy)]
pub struct RobinsonTriangle {
    pub a: Vector3<f32>,
    pub b: Vector3<f32>,
    pub c: Vector3<f32>,
    centre: Vector3<f32>,
}

impl RobinsonTriangle {
    pub fn new(a: Vector3<f32>, b: Vector3<f32>, c: Vector3<f32>) -> Self {
        let centre = 0.5 * (a + c);
        Self { a, b, c, centre }
    }

    /// Return a new triangle that shares the same base, but with the tip flipped.
    pub fn flipped(&self) -> Self {
        let new_b = self.b + 2.0 * (self.centre - self.b);
        Self::new(self.a, new_b, self.c)
    }
}
