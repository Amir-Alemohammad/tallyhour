use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tallyhour_lib::errors::AppError;
use tallyhour_lib::ports::{IdleSource, Notifier, SnapshotSource, TrayView, UiSignal};
use tallyhour_lib::services::DataEpoch;
use tallyhour_lib::types::{IdlePromptView, IdleReading, Notice, TrackingSnapshot, TrayChange};

/// Serves a snapshot the test sets, or panics after `explode`; a clone shares it.
#[derive(Clone)]
pub struct FakeSnapshots {
    served: Arc<Mutex<Result<TrackingSnapshot, AppError>>>,
    exploding: Arc<AtomicBool>,
    restore_on_read: Arc<Mutex<Option<Arc<DataEpoch>>>>,
}

impl FakeSnapshots {
    pub fn new(served: Result<TrackingSnapshot, AppError>) -> FakeSnapshots {
        FakeSnapshots {
            served: Arc::new(Mutex::new(served)),
            exploding: Arc::new(AtomicBool::new(false)),
            restore_on_read: Arc::new(Mutex::new(None)),
        }
    }

    /// Bumps `epoch` during the next read only, as a restore that held the database lock while
    /// the tick waited for it: the snapshot served is already the restored data.
    pub fn restore_during_next_read(&self, epoch: &Arc<DataEpoch>) {
        *self.restore_on_read.lock().unwrap() = Some(Arc::clone(epoch));
    }

    /// Serves `served` from now on, and stops panicking.
    pub fn set(&self, served: Result<TrackingSnapshot, AppError>) {
        self.exploding.store(false, Ordering::SeqCst);
        *self.served.lock().unwrap() = served;
    }

    /// Makes every snapshot panic until the next `set`.
    pub fn explode(&self) {
        self.exploding.store(true, Ordering::SeqCst);
    }
}

impl SnapshotSource for FakeSnapshots {
    fn snapshot(&self) -> Result<TrackingSnapshot, AppError> {
        assert!(
            !self.exploding.load(Ordering::SeqCst),
            "a bug in one tick (test)"
        );
        if let Some(epoch) = self.restore_on_read.lock().unwrap().take() {
            epoch.bump();
        }
        self.served.lock().unwrap().clone()
    }
}

/// Serves an idle reading the test sets (no source until set); a clone shares it.
#[derive(Clone)]
pub struct FakeIdle {
    reading: Arc<Mutex<IdleReading>>,
}

impl Default for FakeIdle {
    fn default() -> FakeIdle {
        FakeIdle {
            reading: Arc::new(Mutex::new(IdleReading::NoSource)),
        }
    }
}

impl FakeIdle {
    /// Some milliseconds idle, or `None` for a system without an idle source.
    pub fn set(&self, idle_ms: Option<u64>) {
        *self.reading.lock().unwrap() = idle_ms.map_or(IdleReading::NoSource, IdleReading::Ms);
    }

    /// Makes every read fail until the next `set`.
    pub fn fail(&self) {
        *self.reading.lock().unwrap() = IdleReading::Failed;
    }
}

impl IdleSource for FakeIdle {
    fn idle_ms(&mut self) -> IdleReading {
        *self.reading.lock().unwrap()
    }
}

/// Records every notice sent.
#[derive(Clone, Default)]
pub struct FakeNotifier {
    sent: Arc<Mutex<Vec<Notice>>>,
}

impl FakeNotifier {
    pub fn sent(&self) -> Vec<Notice> {
        self.sent.lock().unwrap().clone()
    }
}

impl Notifier for FakeNotifier {
    fn notify(&self, notice: &Notice) {
        self.sent.lock().unwrap().push(notice.clone());
    }
}

/// Records every tray change applied, in order.
#[derive(Clone, Default)]
pub struct FakeTray {
    changes: Arc<Mutex<Vec<TrayChange>>>,
}

impl FakeTray {
    pub fn changes(&self) -> Vec<TrayChange> {
        self.changes.lock().unwrap().clone()
    }
}

impl TrayView for FakeTray {
    fn apply(&self, change: &TrayChange) {
        self.changes.lock().unwrap().push(change.clone());
    }
}

/// Records the prompts shown and how often the UI was told the timer changed.
#[derive(Clone, Default)]
pub struct FakeUi {
    prompts: Arc<Mutex<Vec<IdlePromptView>>>,
    timer_changes: Arc<Mutex<usize>>,
}

impl FakeUi {
    pub fn prompts(&self) -> Vec<IdlePromptView> {
        self.prompts.lock().unwrap().clone()
    }

    pub fn timer_changes(&self) -> usize {
        *self.timer_changes.lock().unwrap()
    }
}

impl UiSignal for FakeUi {
    fn idle_prompt(&self, prompt: &IdlePromptView) {
        self.prompts.lock().unwrap().push(prompt.clone());
    }

    fn timer_changed(&self) {
        *self.timer_changes.lock().unwrap() += 1;
    }
}
