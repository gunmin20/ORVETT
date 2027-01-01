//! Single-threaded application host. Systems run in registration order.
use orvett_core::{Clock, EngineConfig, EngineError, Lifecycle, LifecycleEvent};
use orvett_ecs::World;
use std::{fmt, time::Duration};

pub use orvett_core::{Stage, SystemFailure};

/// Registration was attempted after the application left [Lifecycle::Ready].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationError {
    Plugin { state: Lifecycle },
    System { stage: Stage, state: Lifecycle },
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plugin { state } => {
                write!(f, "cannot register a plugin while the app is {state:?}")
            }
            Self::System { stage, state } => write!(
                f,
                "cannot register a system for {stage:?} while the app is {state:?}"
            ),
        }
    }
}

impl std::error::Error for RegistrationError {}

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

type System = Box<dyn FnMut(&mut World, &mut Context<'_>) -> Result<(), String>>;
#[derive(Default)]
struct Schedule(Vec<System>);
impl Schedule {
    fn run(
        &mut self,
        stage: Stage,
        world: &mut World,
        clock: &Clock,
        failures: &mut Vec<SystemFailure>,
    ) -> bool {
        let mut context = Context { clock, exit: false };
        for (index, system) in self.0.iter_mut().enumerate() {
            if let Err(message) = system(world, &mut context) {
                failures.push(SystemFailure {
                    stage,
                    index,
                    message,
                });
                if stage != Stage::Shutdown {
                    break;
                }
            }
        }
        context.exit
    }
}

/// Plugins configure the application before startup.
pub trait Plugin {
    fn build(self, app: &mut App);
}

#[derive(Default)]
struct Schedules {
    startup: Schedule,
    fixed: Schedule,
    update: Schedule,
    shutdown: Schedule,
}
impl Schedules {
    fn schedule(&mut self, stage: Stage) -> &mut Schedule {
        match stage {
            Stage::Startup => &mut self.startup,
            Stage::FixedUpdate => &mut self.fixed,
            Stage::Update => &mut self.update,
            Stage::Shutdown => &mut self.shutdown,
        }
    }
}
pub struct App {
    world: World,
    clock: Clock,
    state: Lifecycle,
    schedules: Schedules,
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
            schedules: Schedules::default(),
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

    /// Panics if configuration has finished. See [Self::try_add_plugin].
    #[track_caller]
    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        self.try_add_plugin(plugin)
            .expect("plugins must be installed before startup")
    }

    /// Build a plugin immediately when ready. Rejection never invokes [Plugin::build].
    /// Panics and side effects inside an accepted plugin remain the plugin's responsibility.
    pub fn try_add_plugin(&mut self, plugin: impl Plugin) -> Result<&mut Self, RegistrationError> {
        if self.state != Lifecycle::Ready {
            return Err(RegistrationError::Plugin { state: self.state });
        }
        plugin.build(self);
        Ok(self)
    }

    /// Panics if configuration has finished. See [Self::try_add_system].
    #[track_caller]
    pub fn add_system(
        &mut self,
        stage: Stage,
        system: impl FnMut(&mut World, &mut Context<'_>) + 'static,
    ) -> &mut Self {
        self.try_add_system(stage, system)
            .expect("register systems before startup")
    }

    /// Append a system while ready. A rejected system is never scheduled.
    pub fn try_add_system(
        &mut self,
        stage: Stage,
        mut system: impl FnMut(&mut World, &mut Context<'_>) + 'static,
    ) -> Result<&mut Self, RegistrationError> {
        self.try_add_fallible_system(stage, move |world, context| {
            system(world, context);
            Ok::<(), std::convert::Infallible>(())
        })
    }

    /// Failures stop normal work and trigger cleanup. All shutdown systems run.
    /// Panics if configuration has finished. See [Self::try_add_fallible_system].
    #[track_caller]
    pub fn add_fallible_system<E: fmt::Display>(
        &mut self,
        stage: Stage,
        system: impl FnMut(&mut World, &mut Context<'_>) -> Result<(), E> + 'static,
    ) -> &mut Self {
        self.try_add_fallible_system(stage, system)
            .expect("register systems before startup")
    }

    /// Register a system that can fail at runtime. Registration errors are immediate.
    /// Execution failures are returned later as [EngineError::Systems].
    pub fn try_add_fallible_system<E: fmt::Display>(
        &mut self,
        stage: Stage,
        mut system: impl FnMut(&mut World, &mut Context<'_>) -> Result<(), E> + 'static,
    ) -> Result<&mut Self, RegistrationError> {
        if self.state != Lifecycle::Ready {
            return Err(RegistrationError::System {
                stage,
                state: self.state,
            });
        }
        self.schedules.schedule(stage).0.push(Box::new(move |w, c| {
            system(w, c).map_err(|e| e.to_string())
        }));
        Ok(self)
    }

    fn run_stage(&mut self, stage: Stage) -> Result<(), EngineError> {
        if stage == Stage::FixedUpdate
            && let Some(i) = self.world.resource_mut::<orvett_input::Input>()
        {
            i.begin_fixed();
        }
        let mut failures = Vec::new();
        let exit =
            self.schedules
                .schedule(stage)
                .run(stage, &mut self.world, &self.clock, &mut failures);
        if let Some(i) = self.world.resource_mut::<orvett_input::Input>() {
            match stage {
                Stage::FixedUpdate => i.end_fixed(),
                Stage::Update => i.end_frame(),
                _ => (),
            }
        }
        if exit || !failures.is_empty() {
            self.stop(failures)?;
        }
        Ok(())
    }

    /// Startup runs once. A startup exit request stops before the first frame.
    pub fn start(&mut self) -> Result<Lifecycle, EngineError> {
        match self.state {
            Lifecycle::Stopped => return Err(EngineError::Stopped),
            Lifecycle::Running => (),
            Lifecycle::Ready => {
                self.transition(Lifecycle::Running);
                self.run_stage(Stage::Startup)?;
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
            self.run_stage(Stage::FixedUpdate)?;
            if self.state == Lifecycle::Stopped {
                return Ok(self.state);
            }
        }
        self.run_stage(Stage::Update)?;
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
    pub fn shutdown(&mut self) -> Result<(), EngineError> {
        self.stop(Vec::new())
    }

    fn stop(&mut self, mut failures: Vec<SystemFailure>) -> Result<(), EngineError> {
        if self.state == Lifecycle::Running {
            self.clock.cancel_pending();
            self.schedules.shutdown.run(
                Stage::Shutdown,
                &mut self.world,
                &self.clock,
                &mut failures,
            );
        }
        if self.state != Lifecycle::Stopped {
            self.transition(Lifecycle::Stopped)
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(EngineError::Systems(failures))
        }
    }
}
