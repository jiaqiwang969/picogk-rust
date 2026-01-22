use nalgebra::Vector3;

/// Spectrum definition (ported from C# `ISpectrum`).
pub trait ISpectrum {
    fn a_get_raw_rgb_list(&self) -> Vec<Vector3<f32>>;
}

/// Port of the C# `RainboxSpectrum` (typo preserved for compatibility).
pub struct RainboxSpectrum;

impl ISpectrum for RainboxSpectrum {
    fn a_get_raw_rgb_list(&self) -> Vec<Vector3<f32>> {
        vec![
            Vector3::new(0.0, 0.0, 255.0),   // blue
            Vector3::new(0.0, 255.0, 0.0),   // green
            Vector3::new(255.0, 255.0, 0.0), // yellow
            Vector3::new(255.0, 130.0, 0.0), // orange
            Vector3::new(255.0, 0.0, 0.0),   // red
        ]
    }
}
