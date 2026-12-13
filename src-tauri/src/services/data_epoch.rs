use std::sync::atomic::{AtomicU64, Ordering};

/// Counts the times all data was replaced (a restore), so the tracking runner, which reads it
/// each tick, drops what it remembers about the old data. Shared, managed state.
#[derive(Debug, Default)]
pub struct DataEpoch {
    count: AtomicU64,
}

impl DataEpoch {
    pub fn current(&self) -> u64 {
        self.count.load(Ordering::SeqCst)
    }

    pub fn bump(&self) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}
