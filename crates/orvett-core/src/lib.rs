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
