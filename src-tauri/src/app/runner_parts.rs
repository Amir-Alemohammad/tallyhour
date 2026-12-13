use std::sync::Arc;

use tallyhour_core::zone::LocalZone;

use crate::ports::{IdleSource, Notifier, SnapshotSource, TrayView, UiSignal};
use crate::services::{DataEpoch, IdleInbox};

/// The adapters and shared state the tracking runner works through.
pub struct RunnerParts {
    pub snapshots: Box<dyn SnapshotSource + Send>,
    pub idle: Box<dyn IdleSource + Send>,
    pub notifier: Box<dyn Notifier + Send>,
    pub tray: Box<dyn TrayView + Send>,
    pub ui: Box<dyn UiSignal + Send>,
    /// Shared with the idle commands, which take the answer.
    pub inbox: Arc<IdleInbox>,
    /// Bumped by a restore; a change makes the runner forget what it remembers.
    pub epoch: Arc<DataEpoch>,
    pub zone: Box<dyn LocalZone + Send>,
}
