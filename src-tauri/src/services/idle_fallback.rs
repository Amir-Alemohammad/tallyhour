use crate::constants::IDLE_UNANSWERED_READS_REUSED;
use crate::types::IdleReading;

/// Turns idle readings into the idle time a tick uses. A read with no answer (failed, or no
/// source, as while gnome-shell restarts) reuses the last good reading for a few ticks in a
/// row, so a brief gap does not end an away stretch early (and keep idle time on the timer);
/// after that it counts as no source. With no good reading to reuse, no source stays none.
#[derive(Debug, Default)]
pub struct IdleFallback {
    last_good: Option<u64>,
    unanswered: u32,
}

impl IdleFallback {
    pub fn idle_ms(&mut self, reading: IdleReading) -> Option<u64> {
        match reading {
            IdleReading::Ms(idle_ms) => self.answered(idle_ms),
            IdleReading::NoSource | IdleReading::Failed => self.unanswered(),
        }
    }

    fn answered(&mut self, idle_ms: u64) -> Option<u64> {
        self.unanswered = 0;
        self.last_good = Some(idle_ms);
        Some(idle_ms)
    }

    fn unanswered(&mut self) -> Option<u64> {
        self.unanswered = self.unanswered.saturating_add(1);
        if self.unanswered > IDLE_UNANSWERED_READS_REUSED {
            self.last_good = None;
        }
        self.last_good
    }
}
