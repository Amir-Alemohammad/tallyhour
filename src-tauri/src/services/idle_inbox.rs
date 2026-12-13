use std::sync::{Mutex, MutexGuard};

use crate::types::{IdlePeriod, IdlePromptView};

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

    fn slot(&self) -> MutexGuard<'_, Option<(IdlePeriod, IdlePromptView)>> {
        self.slot.lock().unwrap_or_else(|poisoned| {
            self.slot.clear_poison();
            let mut slot = poisoned.into_inner();
            *slot = None;
            slot
        })
    }
}
