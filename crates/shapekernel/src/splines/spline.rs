use nalgebra::Vector3;

/// A parametric spline queried by a length ratio in [0, 1].
pub trait Spline {
    fn point_at(&self, length_ratio: f32) -> Vector3<f32>;

    fn points(&self, samples: usize) -> Vec<Vector3<f32>> {
        let samples = samples.max(2);
        let mut out = Vec::with_capacity(samples);
        for i in 0..samples {
            let lr = i as f32 / (samples - 1) as f32;
            out.push(self.point_at(lr));
        }
        out
    }
}
