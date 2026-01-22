pub mod color_scale;
pub mod mesh_painter;
pub mod rotation_animator;
pub mod spectrum;

pub use color_scale::{
    ColorScale, ColorScale3D, CustomColorScale2D, LinearColorScale2D, SmoothColorScale2D,
};
pub use mesh_painter::MeshPainter;
pub use rotation_animator::RotationAnimator;
pub use spectrum::{ISpectrum, RainboxSpectrum};
