//! Scene data and optional GPU rendering.

/// A static scene. RGB background components are linear, in the range 0..=1.
#[derive(Debug)]
pub struct Scene {
    pub background: [f64; 3],
}
impl Scene {
    pub fn clear(background: [f64; 3]) -> Self {
        Self { background }
    }
}

#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "gpu")]
pub use gpu::{RenderError, SurfaceRenderer, render_rgba};
