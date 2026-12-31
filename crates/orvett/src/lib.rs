//! Public entry point for the Orvett Engine.
//!
//! ```
//! use orvett::prelude::*;
//! let mut app = App::default();
//! app.world_mut().insert_resource(0_u64);
//! app.add_system(Stage::FixedUpdate, |world, _| {
//!     *world.resource_mut::<u64>().unwrap() += 1;
//! });
//! app.run_ticks(10)?;
//! app.shutdown()?;
//! assert_eq!(app.world().resource::<u64>(), Some(&10));
//! # Ok::<(), EngineError>(())
//! ```

pub mod prelude {
    pub use orvett_app::{App, Context, Plugin, RegistrationError, Stage, SystemFailure};
    pub use orvett_core::{
        Clock, EngineConfig, EngineError, FrameDiagnostics, Lifecycle, LifecycleEvent,
    };
    pub use orvett_ecs::{ComponentStats, Entity, InvalidEntity, World, WorldStats};
    #[cfg(feature = "render")]
    pub use orvett_render::{Mesh, MeshError, RenderError, Scene, Vertex, render_rgba};
    #[cfg(feature = "render")]
    pub use orvett_window::run_rendered;
    #[cfg(feature = "window")]
    pub use orvett_window::{WindowConfig, WindowError, WindowSize, run_window};
}
