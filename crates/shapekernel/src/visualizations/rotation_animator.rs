use crate::uf;
use picogk::Library;

/// Port of the C# `RotationAnimator`.
///
/// Requires `picogk::Library::go(...)` to have been called so the viewer exists.
pub struct RotationAnimator {
    sleep_seconds: f32,
    orbit_delta_deg: f32,
}

impl Default for RotationAnimator {
    fn default() -> Self {
        Self {
            sleep_seconds: 0.01,
            orbit_delta_deg: 0.5,
        }
    }
}

impl RotationAnimator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_options(sleep_seconds: f32, orbit_delta_deg: f32) -> Self {
        Self {
            sleep_seconds,
            orbit_delta_deg,
        }
    }

    /// Advance the animation by one step.
    pub fn tick(&self) -> picogk::Result<()> {
        let viewer = Library::viewer()?;
        viewer.adjust_view_angles(self.orbit_delta_deg, 0.0);
        Ok(())
    }

    /// Run indefinitely (useful for screen-capture style viewer sessions).
    pub fn run_forever(&self) -> picogk::Result<()> {
        loop {
            uf::wait(self.sleep_seconds);
            self.tick()?;
        }
    }
}
