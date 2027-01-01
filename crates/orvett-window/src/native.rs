use crate::{WindowSize, driver::Driver};
use orvett_app::App;
use orvett_core::{EngineError, Lifecycle};
use orvett_input::Input;
#[cfg(feature = "render")]
use orvett_render::{RenderError, Scene, SurfaceRenderer};
use std::sync::Arc;
use std::{
    fmt,
    num::NonZeroU16,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    error::{EventLoopError, OsError},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

/// Requested physical client size and host cadence. Fixed simulation Hz is independent.
#[derive(Clone, Debug)]
pub struct WindowConfig {
    pub title: String,
    pub size: WindowSize,
    pub frame_rate: NonZeroU16,
}
impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Orvett Engine".into(),
            size: WindowSize {
                width: 960,
                height: 540,
            },
            frame_rate: NonZeroU16::new(60).unwrap(),
        }
    }
}

#[derive(Debug)]
pub enum WindowError {
    #[cfg(feature = "render")]
    Render(RenderError),
    InvalidSize,
    NotReady(Lifecycle),
    EventLoop(EventLoopError),
    Create(OsError),
    Engine(EngineError),
}
impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "render")]
            Self::Render(e) => write!(f, "rendering failed: {e}"),
            Self::InvalidSize => f.write_str("initial window dimensions must be positive"),
            Self::NotReady(state) => write!(f, "window host requires a ready app, got {state:?}"),
            Self::EventLoop(e) => write!(f, "window event loop failed: {e}"),
            Self::Create(e) => write!(f, "window creation failed: {e}"),
            Self::Engine(e) => write!(f, "application failed: {e}"),
        }
    }
}
impl std::error::Error for WindowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            #[cfg(feature = "render")]
            Self::Render(e) => Some(e),
            Self::EventLoop(e) => Some(e),
            Self::Create(e) => Some(e),
            Self::Engine(e) => Some(e),
            _ => None,
        }
    }
}

impl From<PhysicalSize<u32>> for WindowSize {
    fn from(size: PhysicalSize<u32>) -> Self {
        Self {
            width: size.width,
            height: size.height,
        }
    }
}

/// Run one desktop window on the main thread, once per process.
/// Borrows the app, leaving its world available for inspection. The host owns the WindowSize resource.
pub fn run_window(app: &mut App, config: WindowConfig) -> Result<(), WindowError> {
    run(
        app,
        config,
        #[cfg(feature = "render")]
        None,
    )
}

/// Present a static scene while the app advances independently.
#[cfg(feature = "render")]
pub fn run_rendered(app: &mut App, config: WindowConfig, scene: Scene) -> Result<(), WindowError> {
    run(app, config, Some(scene))
}

fn run(
    app: &mut App,
    config: WindowConfig,
    #[cfg(feature = "render")] scene: Option<Scene>,
) -> Result<(), WindowError> {
    if app.state() != Lifecycle::Ready {
        return Err(WindowError::NotReady(app.state()));
    }
    if config.size.width == 0 || config.size.height == 0 {
        return Err(WindowError::InvalidSize);
    }
    let event_loop = EventLoop::new().map_err(WindowError::EventLoop)?;
    let mut host = Host {
        driver: Driver::new(app),
        interval: Duration::from_secs_f64(1.0 / f64::from(config.frame_rate.get())),
        config,
        window: None,
        #[cfg(feature = "render")]
        scene,
        #[cfg(feature = "render")]
        renderer: None,
        error: None,
    };
    let result = event_loop.run_app(&mut host);
    // Also handle OS-driven exit paths without a CloseRequested callback.
    host.driver.close().map_err(WindowError::Engine)?;
    if let Some(error) = host.error {
        return Err(error);
    }
    result.map_err(WindowError::EventLoop)?;
    Ok(())
}

struct Host<'a> {
    driver: Driver<'a>,
    interval: Duration,
    config: WindowConfig,
    window: Option<Arc<Window>>,
    #[cfg(feature = "render")]
    scene: Option<Scene>,
    #[cfg(feature = "render")]
    renderer: Option<SurfaceRenderer>,
    error: Option<WindowError>,
}

impl Host<'_> {
    fn handle(&mut self, events: &ActiveEventLoop, result: Result<Lifecycle, EngineError>) {
        match result {
            Ok(Lifecycle::Running) => (),
            Ok(_) => events.exit(),
            Err(error) => {
                self.error = Some(WindowError::Engine(error));
                events.exit();
            }
        }
    }
}

impl ApplicationHandler for Host<'_> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if events.exiting() {
            return;
        }
        if self.window.is_none() {
            let size = self.config.size;
            let attrs = Window::default_attributes()
                .with_title(&self.config.title)
                .with_inner_size(PhysicalSize::new(size.width, size.height));
            match events.create_window(attrs) {
                Ok(window) => self.window = Some(Arc::new(window)),
                Err(error) => {
                    self.error = Some(WindowError::Create(error));
                    events.exit();
                    return;
                }
            }
        }
        let window = self.window.as_ref().unwrap();
        let size = window.inner_size();
        #[cfg(feature = "render")]
        if let Some(scene) = &self.scene {
            if self.renderer.is_none() {
                match SurfaceRenderer::new(window.clone(), scene, size.width, size.height) {
                    Ok(renderer) => self.renderer = Some(renderer),
                    Err(e) => {
                        self.error = Some(WindowError::Render(e));
                        events.exit();
                        return;
                    }
                }
            }
            window.request_redraw();
        }
        if self.driver.app.world().resource::<Input>().is_none() {
            self.driver
                .app
                .world_mut()
                .insert_resource(Input::default());
        }
        let result = self.driver.resume(size.into(), Instant::now());
        self.handle(events, result);
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        #[cfg(feature = "render")]
        {
            self.renderer = None;
        }
        if let Some(i) = self.driver.app.world_mut().resource_mut::<Input>() {
            i.reset();
        }
        self.driver.suspend();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if events.exiting() || self.window.as_ref().map(|w| w.id()) != Some(id) {
            return;
        }
        if let Some(i) = self.driver.app.world_mut().resource_mut::<Input>() {
            crate::events::apply(i, &event);
        }
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
            WindowEvent::Resized(size) => {
                self.driver.resize(size.into(), Instant::now());
                #[cfg(feature = "render")]
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                    self.window.as_ref().unwrap().request_redraw();
                }
            }
            #[cfg(feature = "render")]
            WindowEvent::RedrawRequested => {
                let window = self.window.as_ref().unwrap();
                if let (Some(renderer), Some(scene)) = (&mut self.renderer, &mut self.scene)
                    && window.is_minimized() != Some(true)
                {
                    let size = window.inner_size();
                    scene.extract_view(self.driver.app.world(), [size.width, size.height]);
                    if let Err(e) = renderer
                        .update(scene)
                        .and_then(|_| renderer.draw(|| window.pre_present_notify()))
                    {
                        self.error = Some(WindowError::Render(e));
                        events.exit();
                    }
                }
            }
            _ => (),
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if events.exiting() {
            return;
        }
        let Some(deadline) = self.driver.deadline(self.interval) else {
            events.set_control_flow(ControlFlow::Wait);
            return;
        };
        let now = Instant::now();
        if now >= deadline {
            let result = self.driver.advance(now);
            self.handle(events, result);
            #[cfg(feature = "render")]
            if self.renderer.is_some() && !events.exiting() {
                self.window.as_ref().unwrap().request_redraw();
            }
            events.set_control_flow(ControlFlow::WaitUntil(now + self.interval));
        } else {
            events.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_invalid_size_before_event_loop_creation() {
        let mut app = App::default();
        let config = WindowConfig {
            size: WindowSize {
                width: 0,
                height: 400,
            },
            ..Default::default()
        };
        assert!(matches!(
            run_window(&mut app, config),
            Err(WindowError::InvalidSize)
        ));
        assert_eq!(app.state(), Lifecycle::Ready);
        assert!(app.world().resource::<WindowSize>().is_none());
    }

    #[test]
    fn reject_running_app_without_interrupting_it() {
        let mut app = App::default();
        app.set_logger(|_| {}).run_ticks(1).unwrap();
        assert!(matches!(
            run_window(&mut app, WindowConfig::default()),
            Err(WindowError::NotReady(Lifecycle::Running))
        ));
        app.run_ticks(1).unwrap();
        assert_eq!(app.clock().tick(), 2);
        app.shutdown().unwrap();
        assert!(matches!(
            run_window(&mut app, WindowConfig::default()),
            Err(WindowError::NotReady(Lifecycle::Stopped))
        ));
    }
}
