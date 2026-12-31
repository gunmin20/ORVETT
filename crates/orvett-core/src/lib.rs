//! Simulation time and engine lifecycle shared by application hosts.
use std::{fmt, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    InvalidFrequency,
    InvalidStepLimit,
    Stopped,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidFrequency => "fixed frequency must be between 1 and 1,000,000,000 Hz",
            Self::InvalidStepLimit => "at least one fixed step per frame is required",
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

/// Frame delta is the full supplied duration, including discarded backlog.
#[derive(Debug, Default)]
pub struct Clock {
    config: EngineConfig,
    frame: u64,
    tick: u64,
    delta: Duration,
    remainder: Duration,
    pending: u32,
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

    /// Discards excess whole steps and any unconsumed steps from the last frame.
    pub fn begin_frame(&mut self, delta: Duration) {
        self.frame = self.frame.saturating_add(1);
        self.delta = delta;
        // Even two maximum Durations in nanoseconds fit in u128.
        let total = self.remainder.as_nanos() + delta.as_nanos();
        let interval = self.fixed_delta().as_nanos();
        self.pending = (total / interval).min(self.config.max_steps.into()) as u32;
        self.remainder = Duration::from_nanos((total % interval) as u64);
    }
    pub fn advance_fixed(&mut self) -> bool {
        if self.pending == 0 {
            return false;
        }
        self.pending -= 1;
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
}
