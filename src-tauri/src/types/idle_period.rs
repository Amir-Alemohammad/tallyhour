use super::EntryKey;

/// A stretch of a running entry during which the user was away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdlePeriod {
    /// The entry the period is about, as it was when the period was seen.
    pub entry: EntryKey,
    pub since_ms: i64,
    pub back_ms: i64,
}

impl IdlePeriod {
    /// The period without the part before `start_ms` (the start of its entry).
    pub fn within(self, start_ms: i64) -> IdlePeriod {
        IdlePeriod {
            since_ms: self.since_ms.max(start_ms),
            ..self
        }
    }

    /// True for the entry with this key (id and start).
    pub fn is_about(&self, entry: EntryKey) -> bool {
        self.entry == entry
    }

    pub fn length_ms(&self) -> i64 {
        self.back_ms - self.since_ms
    }
}
