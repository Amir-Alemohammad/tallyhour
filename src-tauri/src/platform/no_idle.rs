use crate::ports::IdleSource;
use crate::types::IdleReading;

/// For systems that cannot tell idle time: only sleep gaps count there.
#[cfg_attr(any(target_os = "linux", target_os = "macos"), allow(dead_code))]
pub struct NoIdle;

impl IdleSource for NoIdle {
    fn idle_ms(&mut self) -> IdleReading {
        IdleReading::NoSource
    }
}
