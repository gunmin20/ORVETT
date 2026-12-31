use crate::{WindowSize, driver::Driver};
use orvett_app::App;
use orvett_core::{EngineError, Lifecycle};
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
    InvalidSize,
    NotReady(Lifecycle),
    EventLoop(EventLoopError),
    Create(OsError),
    Engine(EngineError),
}
impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
/// Returns the stopped app for inspection. The host owns the WindowSize resource.
pub fn run_window(app: App, config: WindowConfig) -> Result<App, WindowError> {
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
        error: None,
    };
    let result = event_loop.run_app(&mut host);
    // Also handle OS-driven exit paths without a CloseRequested callback.
    host.driver.close().map_err(WindowError::Engine)?;
    if let Some(error) = host.error {
        return Err(error);
    }
    result.map_err(WindowError::EventLoop)?;
    Ok(host.driver.app)
}

struct Host {
    driver: Driver,
    interval: Duration,
    config: WindowConfig,
    window: Option<Window>,
    error: Option<WindowError>,
}

impl Host {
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

impl ApplicationHandler for Host {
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
                Ok(window) => self.window = Some(window),
                Err(error) => {
                    self.error = Some(WindowError::Create(error));
                    events.exit();
                    return;
                }
            }
        }
        let size = self.window.as_ref().unwrap().inner_size();
        let result = self.driver.resume(size.into(), Instant::now());
        self.handle(events, result);
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.driver.suspend();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if events.exiting() || self.window.as_ref().map(Window::id) != Some(id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
            WindowEvent::Resized(size) => self.driver.resize(size.into(), Instant::now()),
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
            events.set_control_flow(ControlFlow::WaitUntil(now + self.interval));
        } else {
            events.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
    }
}
