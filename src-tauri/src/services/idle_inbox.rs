use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::types::{EntryKey, EntryView, IdlePeriod, IdlePromptView};

/// Holds the one idle prompt waiting for the user's answer, shared by the tracking loop and
/// the commands. Each prompt gets the next number, which its answer must name. A poisoned
/// lock is treated as an empty inbox.
#[derive(Debug)]
pub struct IdleInbox {
    slot: Mutex<Option<(IdlePeriod, IdlePromptView)>>,
    next_id: AtomicI64,
}

impl Default for IdleInbox {
    fn default() -> IdleInbox {
        IdleInbox {
            slot: Mutex::new(None),
            next_id: AtomicI64::new(1),
        }
    }
}

impl IdleInbox {
    /// Holds the prompt `prompt` makes from its number and gives it back; `None`, and the
    /// waiting prompt stays as it was, when one is already open. The prompt is built before
    /// the lock is taken, so a refused one still uses up its number: numbers stay unique and
    /// increasing, not consecutive. Ids follow the order of `put` calls only because there
    /// is a single producer, the tracking thread; with two, a slower one could store a lower
    /// id after a higher one was already stored and answered.
    pub fn put(
        &self,
        period: IdlePeriod,
        prompt: impl FnOnce(i64) -> IdlePromptView,
    ) -> Option<IdlePromptView> {
        let prompt = prompt(self.next_id.fetch_add(1, Ordering::Relaxed));
        let mut slot = self.slot();
        if slot.is_some() {
            return None;
        }
        *slot = Some((period, prompt.clone()));
        Some(prompt)
    }

    pub fn pending(&self) -> Option<IdlePromptView> {
        self.slot().as_ref().map(|(_, prompt)| prompt.clone())
    }

    pub fn is_open(&self) -> bool {
        self.slot().is_some()
    }

    /// The waiting period when the waiting prompt is `prompt_id`; it stays in the inbox.
    pub fn period_of(&self, prompt_id: i64) -> Option<IdlePeriod> {
        self.slot()
            .as_ref()
            .filter(|(_, prompt)| prompt.prompt_id == prompt_id)
            .map(|(period, _)| *period)
    }

    /// Clears the inbox when the waiting prompt is still `prompt_id`, so a prompt that came
    /// in meanwhile is kept. True when it was cleared.
    pub fn take_if(&self, prompt_id: i64) -> bool {
        let mut slot = self.slot();
        let same = slot
            .as_ref()
            .is_some_and(|(_, prompt)| prompt.prompt_id == prompt_id);
        if same {
            *slot = None;
        }
        same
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

    /// Drops any waiting prompt, as after a restore replaced the entry it was about. True when
    /// one was dropped.
    pub fn clear(&self) -> bool {
        self.slot().take().is_some()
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
