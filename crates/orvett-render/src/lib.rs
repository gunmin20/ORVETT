//! Scene data and optional GPU rendering.

/// A static scene. RGB background components are linear, in the range 0..=1.
#[derive(Debug)]
pub struct Scene {
    pub background: [f64; 3],
    #[cfg(feature = "gpu")]
    pub(crate) triangle: bool,
}
impl Scene {
    pub fn triangle() -> Self {
        Self {
            background: [0.005, 0.009, 0.028],
            #[cfg(feature = "gpu")]
            triangle: true,
        }
    }
    pub fn clear(background: [f64; 3]) -> Self {
        Self {
            background,
            #[cfg(feature = "gpu")]
            triangle: false,
        }
    }
}

#[cfg(feature = "gpu")]
mod gpu;
#[cfg(feature = "gpu")]
pub use gpu::{RenderError, SurfaceRenderer, render_rgba};
