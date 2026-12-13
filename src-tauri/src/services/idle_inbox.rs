use std::sync::{Mutex, MutexGuard};

use crate::types::{EntryKey, EntryView, IdlePeriod, IdlePromptView};

/// Holds the one idle prompt waiting for the user's answer, shared by the tracking loop and
/// the commands. A poisoned lock is treated as an empty inbox.
#[derive(Debug, Default)]
pub struct IdleInbox {
    slot: Mutex<Option<(IdlePeriod, IdlePromptView)>>,
}

impl IdleInbox {
    /// Holds the prompt; false, and nothing changes, when one is already open.
    pub fn put(&self, period: IdlePeriod, prompt: IdlePromptView) -> bool {
        let mut slot = self.slot();
        if slot.is_some() {
            return false;
        }
        *slot = Some((period, prompt));
        true
    }

    pub fn pending(&self) -> Option<IdlePromptView> {
        self.slot().as_ref().map(|(_, prompt)| prompt.clone())
    }

    pub fn is_open(&self) -> bool {
        self.slot().is_some()
    }

    /// Clears the inbox and gives the period that was waiting, if any.
    pub fn take(&self) -> Option<IdlePeriod> {
        self.slot().take().map(|(period, _)| period)
    }

    /// Drops a waiting prompt that is not about `running` (matched by id and start), as when
    /// the timer was stopped or changed while the dialog waited. True when one was dropped.
    pub fn expire_unless(&self, running: Option<&EntryView>) -> bool {
        let mut slot = self.slot();
        let stale = slot.as_ref().is_some_and(|(period, _)| {
            !running.is_some_and(|entry| period.is_about(EntryKey::of_view(entry)))
        });
        if stale {
            *slot = None;
        }
        stale
    }

    fn slot(&self) -> MutexGuard<'_, Option<(IdlePeriod, IdlePromptView)>> {
        self.slot.lock().unwrap_or_else(|poisoned| {
            self.slot.clear_poison();
            let mut slot = poisoned.into_inner();
            *slot = None;
            slot
        })
    }
}
