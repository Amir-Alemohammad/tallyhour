use crate::constants::IDLE_FAILED_READS_REUSED;
use crate::types::IdleReading;

/// Turns idle readings into the idle time a tick uses. A failed read reuses the last good
/// reading for a few ticks, so a brief error does not end an away stretch early (and keep
/// idle time on the timer); after that it counts as no source.
#[derive(Debug, Default)]
pub struct IdleFallback {
    last_good: Option<u64>,
    failures: u32,
}

impl IdleFallback {
    pub fn idle_ms(&mut self, reading: IdleReading) -> Option<u64> {
        match reading {
            IdleReading::Ms(idle_ms) => self.remember(Some(idle_ms)),
            IdleReading::NoSource => self.remember(None),
            IdleReading::Failed => self.failed(),
        }
    }

    fn remember(&mut self, idle_ms: Option<u64>) -> Option<u64> {
        self.failures = 0;
        self.last_good = idle_ms;
        idle_ms
    }

    fn failed(&mut self) -> Option<u64> {
        self.failures = self.failures.saturating_add(1);
        self.last_good
            .filter(|_| self.failures <= IDLE_FAILED_READS_REUSED)
    }
}
