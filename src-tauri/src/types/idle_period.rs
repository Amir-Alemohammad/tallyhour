/// A stretch of a running entry during which the user was away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdlePeriod {
    pub entry_id: i64,
    /// The start of that entry when the period was seen: with the id, it tells the entry
    /// apart from a later one that reused the id.
    pub entry_start_ms: i64,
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

    /// True for the entry with this id and start: ids are reused after a discard, so the id
    /// alone could name a later entry.
    pub fn is_about(&self, entry_id: i64, entry_start_ms: i64) -> bool {
        self.entry_id == entry_id && self.entry_start_ms == entry_start_ms
    }

    pub fn length_ms(&self) -> i64 {
        self.back_ms - self.since_ms
    }
}
