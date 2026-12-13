use super::IdleInbox;
use crate::ports::UiSignal;

/// Tells the window and the idle inbox that a restore replaced the data: the waiting idle
/// prompt is dropped now and the window reloads. The tracking runner forgets its own memory
/// when it sees the `DataEpoch` the restore bumped.
pub struct DataReset<'a> {
    inbox: &'a IdleInbox,
}

impl<'a> DataReset<'a> {
    pub fn new(inbox: &'a IdleInbox) -> DataReset<'a> {
        DataReset { inbox }
    }

    pub fn after_restore(&self, ui: &dyn UiSignal) {
        self.inbox.clear();
        ui.timer_changed();
    }
}
