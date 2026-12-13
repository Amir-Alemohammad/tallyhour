use super::{DataEpoch, IdleInbox};
use crate::ports::UiSignal;

/// Drops every in-memory state about the data after a restore replaced it: the waiting idle
/// prompt now, the tracking runner's memory on its next tick (through the epoch), and the
/// window's views (through the timer signal).
pub struct DataReset<'a> {
    inbox: &'a IdleInbox,
    epoch: &'a DataEpoch,
}

impl<'a> DataReset<'a> {
    pub fn new(inbox: &'a IdleInbox, epoch: &'a DataEpoch) -> DataReset<'a> {
        DataReset { inbox, epoch }
    }

    pub fn after_restore(&self, ui: &dyn UiSignal) {
        self.inbox.clear();
        self.epoch.bump();
        ui.timer_changed();
    }
}
