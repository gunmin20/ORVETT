//! Simulation time and engine lifecycle shared by application hosts.
use std::{fmt, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Startup,
    FixedUpdate,
    Update,
    Shutdown,
}

/// Index is zero-based within the stage, including infallible systems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemFailure {
    pub stage: Stage,
    pub index: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    InvalidFrequency,
    InvalidStepLimit,
    Stopped,
    Systems(Vec<SystemFailure>),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidFrequency => "fixed frequency must be between 1 and 1,000,000,000 Hz",
            Self::InvalidStepLimit => "at least one fixed step per frame is required",
            Self::Systems(errors) => {
                f.write_str("system failure")?;
                for error in errors {
                    write!(f, " [{:?} #{}] {}", error.stage, error.index, error.message)?;
                }
                return Ok(());
            }
            Self::Stopped => "application has stopped",
        })
    }
}
impl std::error::Error for EngineError {}

#[derive(Debug, Clone, Copy)]
pub struct EngineConfig {
    interval: Duration,
    max_steps: u32,
}

impl EngineConfig {
    /// Rounds the interval to the nearest nanosecond.
    pub fn new(hz: u32, max_steps: u32) -> Result<Self, EngineError> {
        if !(1..=1_000_000_000).contains(&hz) {
            return Err(EngineError::InvalidFrequency);
        }
        if max_steps == 0 {
            return Err(EngineError::InvalidStepLimit);
        }
        let hz = u64::from(hz);
        Ok(Self {
            interval: Duration::from_nanos((1_000_000_000 + hz / 2) / hz),
            max_steps,
        })
    }
    pub fn max_steps(self) -> u32 {
        self.max_steps
    }
    pub fn fixed_delta(self) -> Duration {
        self.interval
    }
}
impl Default for EngineConfig {
    fn default() -> Self {
        Self::new(60, 8).unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    Ready,
    Running,
    Stopped,
}

/// A structured record for an application-local log sink.
#[derive(Debug, Clone, Copy)]
pub struct LifecycleEvent {
    pub state: Lifecycle,
    pub frame: u64,
    pub tick: u64,
}

/// Fixed steps for the current or most recent frame. All counts start at zero.
/// Due equals executed + pending + dropped + cancelled throughout the frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameDiagnostics {
    /// Whole intervals available after adding the previous fractional remainder.
    pub due: u128,
    /// Steps advanced, including the current step inside a fixed system.
    pub executed: u32,
    /// Steps excluded by the per-frame limit.
    pub dropped: u128,
    /// Admitted steps explicitly cancelled before they could run.
    pub cancelled: u32,
    /// Steps still available to advance.
    pub pending: u32,
}

/// Frame delta is the full supplied duration, including discarded backlog.
#[derive(Debug, Default)]
pub struct Clock {
    config: EngineConfig,
    frame: u64,
    tick: u64,
    delta: Duration,
    remainder: Duration,
    diagnostics: FrameDiagnostics,
}
impl Clock {
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }
    pub fn frame(&self) -> u64 {
        self.frame
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn delta(&self) -> Duration {
        self.delta
    }
    pub fn fixed_delta(&self) -> Duration {
        self.config.fixed_delta()
    }
    pub fn remainder(&self) -> Duration {
        self.remainder
    }

    /// Fraction of one fixed interval carried into the next frame, in [0, 1).
    ///
    /// After fixed updates, blend the previous and current simulation samples
    /// with this weight for display. An exact tick boundary selects the previous
    /// sample. Whole steps dropped or cancelled never contribute to the weight.
    pub fn interpolation_alpha(&self) -> f64 {
        // Both durations are at most one second and exact in f64 nanoseconds.
        self.remainder.as_nanos() as f64 / self.fixed_delta().as_nanos() as f64
    }

    /// Returns a snapshot, replaced on the next call to begin_frame.
    pub fn diagnostics(&self) -> FrameDiagnostics {
        self.diagnostics
    }

    /// Cancel all remaining steps without changing fractional time.
    pub fn cancel_pending(&mut self) {
        self.diagnostics.cancelled += std::mem::take(&mut self.diagnostics.pending);
    }

    /// Discards excess whole steps and any unconsumed steps from the last frame.
    pub fn begin_frame(&mut self, delta: Duration) {
        self.frame = self.frame.saturating_add(1);
        self.delta = delta;
        // Even two maximum Durations in nanoseconds fit in u128.
        let total = self.remainder.as_nanos() + delta.as_nanos();
        let interval = self.fixed_delta().as_nanos();
        let due = total / interval;
        let pending = due.min(self.config.max_steps.into()) as u32;
        self.diagnostics = FrameDiagnostics {
            due,
            pending,
            dropped: due - u128::from(pending),
            ..FrameDiagnostics::default()
        };
        self.remainder = Duration::from_nanos((total % interval) as u64);
    }
    pub fn advance_fixed(&mut self) -> bool {
        if self.diagnostics.pending == 0 {
            return false;
        }
        self.diagnostics.pending -= 1;
        self.diagnostics.executed += 1;
        self.tick = self.tick.saturating_add(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_config() {
        assert_eq!(
            EngineConfig::new(0, 1).unwrap_err(),
            EngineError::InvalidFrequency
        );
        assert!(EngineConfig::new(1_000_000_001, 1).is_err());
        assert_eq!(
            EngineConfig::new(60, 0).unwrap_err(),
            EngineError::InvalidStepLimit
        );
    }
    #[test]
    fn accumulation_and_cap() {
        let mut c = Clock::new(EngineConfig::new(10, 2).unwrap());
        c.begin_frame(Duration::from_millis(70));
        assert!(!c.advance_fixed());
        c.begin_frame(Duration::from_millis(450));
        assert!(c.advance_fixed() && c.advance_fixed() && !c.advance_fixed());
        assert_eq!(c.remainder(), Duration::from_millis(20));
        c.begin_frame(Duration::from_millis(80));
        assert!(c.advance_fixed() && !c.advance_fixed());
        assert_eq!(
            (c.frame(), c.tick(), c.delta()),
            (3, 3, Duration::from_millis(80))
        );
    }
    #[test]
    fn maximum_delta_with_carry() {
        let mut c = Clock::default();
        c.begin_frame(Duration::from_nanos(1));
        c.begin_frame(Duration::MAX);
        while c.advance_fixed() {}
        assert_eq!(c.tick(), 8);
        assert!(c.remainder() < c.fixed_delta());
    }

    #[test]
    fn counts_survive_extreme_frequency_and_duration() {
        let mut c = Clock::new(EngineConfig::new(1_000_000_000, u32::MAX).unwrap());
        c.begin_frame(Duration::MAX);
        assert!(c.advance_fixed());
        c.cancel_pending();
        c.cancel_pending();
        assert!(!c.advance_fixed());
        assert_eq!(
            c.diagnostics(),
            FrameDiagnostics {
                due: Duration::MAX.as_nanos(),
                dropped: Duration::MAX.as_nanos() - u128::from(u32::MAX),
                executed: 1,
                cancelled: u32::MAX - 1,
                pending: 0
            }
        );
        c.begin_frame(Duration::ZERO);
        assert_eq!(c.diagnostics(), FrameDiagnostics::default());
    }

    #[test]
    fn fractional_carry_is_conserved_across_caps_and_cancellation() {
        let mut c = Clock::new(EngineConfig::new(10, 3).unwrap());
        let mut elapsed = 0_u128;
        let mut accounted = 0_u128;
        for ms in [99, 1, 350, 970, 80, 0, 100, 500] {
            let delta = Duration::from_millis(ms);
            elapsed += delta.as_nanos();
            c.begin_frame(delta);
            while c.advance_fixed() {
                let d = c.diagnostics();
                assert_eq!(d.due, d.dropped + u128::from(d.executed + d.pending));
                if d.executed == 2 {
                    c.cancel_pending();
                }
            }
            let d = c.diagnostics();
            assert_eq!(d.pending, 0);
            assert_eq!(d.dropped, d.due.saturating_sub(3));
            accounted += d.dropped + u128::from(d.executed + d.cancelled);
            assert_eq!(
                elapsed,
                accounted * c.fixed_delta().as_nanos() + c.remainder().as_nanos()
            );
        }
    }

    #[test]
    fn interpolation_uses_only_the_fractional_remainder() {
        let mut c = Clock::new(EngineConfig::new(10, 2).unwrap());
        assert_eq!(c.interpolation_alpha(), 0.0);
        c.begin_frame(Duration::from_millis(75));
        assert_eq!(c.interpolation_alpha(), 0.75);
        c.begin_frame(Duration::from_millis(450));
        assert!(c.advance_fixed());
        c.cancel_pending();
        assert_eq!(c.diagnostics().dropped, 3);
        assert_eq!(c.interpolation_alpha(), 0.25);
        c.begin_frame(Duration::from_millis(75));
        assert_eq!(c.interpolation_alpha(), 0.0);
    }

    #[test]
    fn interpolation_stays_below_one_at_interval_extremes() {
        for hz in [1, 60, 1_000_000_000] {
            let mut c = Clock::new(EngineConfig::new(hz, 1).unwrap());
            let ns = Duration::from_nanos(1);
            c.begin_frame(c.fixed_delta() - ns);
            let alpha = c.interpolation_alpha();
            assert!((0.0..1.0).contains(&alpha));
            assert_eq!(alpha > 0.0, c.fixed_delta() > ns);
            c.begin_frame(ns);
            assert_eq!(c.interpolation_alpha(), 0.0);
            c.begin_frame(Duration::MAX);
            assert!((0.0..1.0).contains(&c.interpolation_alpha()));
        }
    }
}
