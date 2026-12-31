//! Single-threaded application host. Systems run in registration order.
use orvett_core::{Clock, EngineConfig, EngineError, Lifecycle, LifecycleEvent};
use orvett_ecs::World;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Startup,
    FixedUpdate,
    Update,
    Shutdown,
}

pub struct Context<'a> {
    pub clock: &'a Clock,
    exit: bool,
}
impl Context<'_> {
    /// Finish this stage, skip subsequent updates and run shutdown.
    pub fn request_exit(&mut self) {
        self.exit = true;
    }
}

type System = Box<dyn FnMut(&mut World, &mut Context<'_>)>;
#[derive(Default)]
struct Schedule(Vec<System>);
impl Schedule {
    fn run(&mut self, world: &mut World, clock: &Clock) -> bool {
        let mut context = Context { clock, exit: false };
        for system in &mut self.0 {
            system(world, &mut context)
        }
        context.exit
    }
}

/// Plugins configure the application before startup.
pub trait Plugin {
    fn build(self, app: &mut App);
}

pub struct App {
    world: World,
    clock: Clock,
    state: Lifecycle,
    startup: Schedule,
    fixed: Schedule,
    update: Schedule,
    shutdown: Schedule,
    logger: Box<dyn FnMut(LifecycleEvent)>,
}

impl Default for App {
    fn default() -> Self {
        Self::new(EngineConfig::default())
    }
}
impl App {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            world: World::default(),
            clock: Clock::new(config),
            state: Lifecycle::Ready,
            startup: Schedule::default(),
            fixed: Schedule::default(),
            update: Schedule::default(),
            shutdown: Schedule::default(),
            logger: Box::new(|event| {
                use std::io::Write;
                let line = format!(
                    "level=INFO event=lifecycle state={:?} frame={} tick={}\n",
                    event.state, event.frame, event.tick
                );
                let _ = std::io::stderr().write_all(line.as_bytes());
            }),
        }
    }
    pub fn set_logger(&mut self, logger: impl FnMut(LifecycleEvent) + 'static) -> &mut Self {
        self.logger = Box::new(logger);
        self
    }
    fn transition(&mut self, state: Lifecycle) {
        self.state = state;
        (self.logger)(LifecycleEvent {
            state,
            frame: self.clock.frame(),
            tick: self.clock.tick(),
        });
    }
    pub fn state(&self) -> Lifecycle {
        self.state
    }
    pub fn clock(&self) -> &Clock {
        &self.clock
    }
    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Panics if configuration has finished.
    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        assert_eq!(
            self.state,
            Lifecycle::Ready,
            "plugins must be installed before startup"
        );
        plugin.build(self);
        self
    }
    /// Panics if configuration has finished.
    pub fn add_system(
        &mut self,
        stage: Stage,
        system: impl FnMut(&mut World, &mut Context<'_>) + 'static,
    ) -> &mut Self {
        assert_eq!(
            self.state,
            Lifecycle::Ready,
            "register systems before startup"
        );
        let schedule = match stage {
            Stage::Startup => &mut self.startup,
            Stage::FixedUpdate => &mut self.fixed,
            Stage::Update => &mut self.update,
            Stage::Shutdown => &mut self.shutdown,
        };
        schedule.0.push(Box::new(system));
        self
    }

    /// Startup runs once. A startup exit request stops before the first frame.
    pub fn start(&mut self) -> Result<Lifecycle, EngineError> {
        match self.state {
            Lifecycle::Stopped => return Err(EngineError::Stopped),
            Lifecycle::Running => (),
            Lifecycle::Ready => {
                self.transition(Lifecycle::Running);
                if self.startup.run(&mut self.world, &self.clock) {
                    self.shutdown()
                }
            }
        }
        Ok(self.state)
    }

    /// Supply elapsed time explicitly. No wall clock or display is required.
    pub fn step(&mut self, delta: Duration) -> Result<Lifecycle, EngineError> {
        if self.start()? == Lifecycle::Stopped {
            return Ok(self.state);
        }
        self.clock.begin_frame(delta);
        while self.clock.advance_fixed() {
            if self.fixed.run(&mut self.world, &self.clock) {
                self.shutdown();
                return Ok(self.state);
            }
        }
        if self.update.run(&mut self.world, &self.clock) {
            self.shutdown()
        }
        Ok(self.state)
    }

    /// Advance up to the requested number of single-tick frames without sleeping.
    /// Leaves the app running unless a system requests exit.
    pub fn run_ticks(&mut self, count: u64) -> Result<Lifecycle, EngineError> {
        self.start()?;
        for _ in 0..count {
            if self.state == Lifecycle::Stopped {
                break;
            }
            self.step(self.clock.fixed_delta())?;
        }
        Ok(self.state)
    }

    /// Idempotent. An application stopped before startup has no cleanup to run.
    pub fn shutdown(&mut self) {
        if self.state == Lifecycle::Running {
            self.clock.cancel_pending();
            self.shutdown.run(&mut self.world, &self.clock);
        }
        if self.state != Lifecycle::Stopped {
            self.transition(Lifecycle::Stopped)
        }
    }
}
