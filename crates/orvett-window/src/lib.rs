//! Desktop window hosting with a display-independent frame driver.

/// Current client area in physical pixels. Either dimension can be zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSize {
    pub width: u32,
    pub height: u32,
}

#[cfg(any(feature = "native", test))]
mod driver;

#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
pub use native::{WindowConfig, WindowError, run_window};

#[cfg(feature = "render")]
pub use native::run_rendered;

#[cfg(feature = "native")]
mod events;
