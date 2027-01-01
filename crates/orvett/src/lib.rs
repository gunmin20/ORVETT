#![cfg_attr(feature="render",doc=include_str!("../../../docs/SPRITES.md"))]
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
    pub use orvett_assets::*;
    #[cfg(feature = "audio")]
    pub use orvett_audio::*;
    pub use orvett_collision::*;
    pub use orvett_core::{
        Clock, EngineConfig, EngineError, FrameDiagnostics, Lifecycle, LifecycleEvent,
    };
    pub use orvett_ecs::{ComponentStats, Entity, InvalidEntity, World, WorldStats};
    pub use orvett_input::{ActionMap, Button, Input, KeyCode, MouseButton};
    #[cfg(feature = "render")]
    pub use orvett_render::{
        AnimationClip, AnimationFrame, AnimationPlayer, AtlasRegion, Camera2D, CameraError, Filter,
        Mat4, Mesh, MeshError, Playback, RenderError, RenderStats, Scene, Sprite, SpriteSheet,
        Texture, TextureAtlas, TextureError, TexturedQuad, Transform2D, Vertex, render_rgba,
    };
    pub use orvett_scene::{
        ComponentKind, Link, ObjectId, ObjectName, Scene as WorldScene, SceneError, SceneId,
        SceneLoader, SceneManager, SceneMetadata, SceneSerializer, SceneVersion,
    };
    pub use orvett_tilemap::*;
    #[cfg(feature = "render")]
    pub use orvett_window::run_rendered;
    #[cfg(feature = "window")]
    pub use orvett_window::{WindowConfig, WindowError, WindowSize, run_window};
}

/// Render an offscreen diagnostic frame and write an RGBA PNG.
#[cfg(feature = "render")]
pub fn capture_png(
    scene: &orvett_render::Scene,
    width: u32,
    height: u32,
    path: impl AsRef<std::path::Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let pixels = orvett_render::render_rgba(scene, width, height)?;
    let file = std::fs::File::create(path)?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    png.set_color(png::ColorType::Rgba);
    png.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer = png.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(())
}
