use super::WindowSize;
use orvett_app::App;
use orvett_core::{EngineError, Lifecycle};
use std::time::{Duration, Instant};

/// Desktop callbacks supply timestamps explicitly so tests need no event loop.
pub(super) struct Driver<'a> {
    pub app: &'a mut App,
    resumed: bool,
    last: Option<Instant>,
}

impl<'a> Driver<'a> {
    pub fn new(app: &'a mut App) -> Self {
        Self {
            app,
            resumed: false,
            last: None,
        }
    }

    pub fn resume(&mut self, size: WindowSize, now: Instant) -> Result<Lifecycle, EngineError> {
        self.resumed = true;
        self.resize(size, now);
        self.app.start()
    }

    pub fn suspend(&mut self) {
        self.resumed = false;
        self.last = None;
    }

    pub fn resize(&mut self, size: WindowSize, now: Instant) {
        let previous = self.app.world_mut().insert_resource(size);
        // Events may have arrived while simulation was paused at zero size.
        if previous.is_some_and(|s| s.width == 0 || s.height == 0)
            && let Some(input) = self.app.world_mut().resource_mut::<orvett_input::Input>()
        {
            input.reset_pointer();
        }
        if !self.resumed || size.width == 0 || size.height == 0 {
            self.last = None;
        } else {
            // Ordinary resizes must not discard elapsed simulation time.
            self.last.get_or_insert(now);
        }
    }

    pub fn deadline(&self, interval: Duration) -> Option<Instant> {
        self.last.map(|last| last + interval)
    }

    pub fn advance(&mut self, now: Instant) -> Result<Lifecycle, EngineError> {
        let Some(last) = self.last else {
            return Ok(self.app.state());
        };
        let Some(delta) = now.checked_duration_since(last) else {
            return Ok(self.app.state());
        };
        self.last = Some(now);
        self.app.step(delta)
    }

    pub fn close(&mut self) -> Result<(), EngineError> {
        self.suspend();
        self.app.shutdown()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvett_app::Stage;
    use orvett_core::EngineConfig;

    const SIZE: WindowSize = WindowSize {
        width: 800,
        height: 600,
    };

    fn configured_app() -> App {
        let mut app = App::new(EngineConfig::new(10, 2).unwrap());
        app.set_logger(|_| {})
            .add_system(Stage::Startup, |w, _| {
                assert_eq!(w.resource::<WindowSize>(), Some(&SIZE));
                w.insert_resource(0_u32);
            })
            .add_system(Stage::Shutdown, |w, _| {
                *w.resource_mut::<u32>().unwrap() += 1
            });
        app
    }

    #[test]
    fn resize_keeps_elapsed_time_and_publishes_physical_size() {
        let mut app = configured_app();
        let mut h = Driver::new(&mut app);
        let t = Instant::now();
        h.resume(SIZE, t).unwrap();
        let size = WindowSize {
            width: 1024,
            ..SIZE
        };
        h.resize(size, t + Duration::from_millis(80));
        assert_eq!(h.app.world().resource::<WindowSize>(), Some(&size));
        assert_eq!(
            h.deadline(Duration::from_millis(100)),
            Some(t + Duration::from_millis(100))
        );
        h.advance(t + Duration::from_millis(350)).unwrap();
        assert_eq!(h.app.clock().tick(), 2);
        assert_eq!(h.app.clock().diagnostics().dropped, 1);
        assert_eq!(h.app.clock().remainder(), Duration::from_millis(50));
    }

    #[test]
    fn pause_excludes_inactive_time_but_preserves_remainder() {
        let mut app = configured_app();
        let mut h = Driver::new(&mut app);
        let t = Instant::now();
        h.resume(SIZE, t).unwrap();
        h.advance(t + Duration::from_millis(50)).unwrap();
        h.resize(
            WindowSize { width: 0, ..SIZE },
            t + Duration::from_millis(50),
        );
        h.advance(t + Duration::from_secs(10)).unwrap();
        assert_eq!(h.app.clock().frame(), 1);
        h.resize(SIZE, t + Duration::from_secs(10));
        h.advance(t + Duration::from_millis(10050)).unwrap();
        assert_eq!(h.app.clock().tick(), 1);
        h.suspend();
        h.resize(SIZE, t + Duration::from_secs(15));
        assert_eq!(h.deadline(Duration::from_secs(1)), None);
        h.resume(SIZE, t + Duration::from_secs(30)).unwrap();
        h.advance(t + Duration::from_millis(30100)).unwrap();
        assert_eq!(h.app.clock().tick(), 2);
        assert_eq!(h.app.clock().diagnostics().dropped, 0);
    }

    #[test]
    fn close_is_idempotent_and_stops_advancement() {
        let mut app = configured_app();
        let mut h = Driver::new(&mut app);
        let t = Instant::now();
        h.resume(SIZE, t).unwrap();
        h.close().unwrap();
        h.close().unwrap();
        assert_eq!(h.advance(t).unwrap(), Lifecycle::Stopped);
        assert_eq!(h.app.world().resource::<u32>(), Some(&1));
        assert_eq!(h.app.clock().frame(), 0);
    }

    #[test]
    fn system_failure_propagates_after_cleanup() {
        let mut app = configured_app();
        let mut h = Driver::new(&mut app);
        h.app
            .add_fallible_system(Stage::Update, |_, _| Err("update failed"));
        let t = Instant::now();
        h.resume(SIZE, t).unwrap();
        assert!(matches!(h.advance(t), Err(EngineError::Systems(_))));
        h.close().unwrap();
        assert_eq!(h.app.world().resource::<u32>(), Some(&1));
    }

    #[test]
    fn only_restore_from_zero_size_breaks_motion() {
        use orvett_input::Input;
        let mut app = configured_app();
        app.world_mut().insert_resource(Input::default());
        let mut h = Driver::new(&mut app);
        let t = Instant::now();
        h.resume(SIZE, t).unwrap();
        h.resize(WindowSize { height: 0, ..SIZE }, t);
        h.app
            .world_mut()
            .resource_mut::<Input>()
            .unwrap()
            .move_to([1., 2.]);
        h.resize(SIZE, t);
        let i = h.app.world_mut().resource_mut::<Input>().unwrap();
        i.move_to([600., 300.]);
        assert_eq!(i.mouse_delta(), [0.; 2]);
        h.resize(WindowSize { width: 900, ..SIZE }, t);
        let i = h.app.world_mut().resource_mut::<Input>().unwrap();
        i.move_to([602., 301.]);
        assert_eq!(i.mouse_delta(), [2., 1.]);
    }
}
