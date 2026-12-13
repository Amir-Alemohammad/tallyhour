use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::constants::PICK_AGAIN;
use crate::errors::AppError;
use crate::types::Taken;

/// Holds one picked value in Rust between preview and commit, so the webview never sees the path.
///
/// Every `put` and `clear` starts a new generation, so a value taken for a use that failed is
/// put back only when nothing was picked or cancelled meanwhile.
///
/// Lock order is always staging, then the database; nothing takes them the other way round.
/// `f` in `with` may take the database lock, and no database closure may touch a staging.
pub struct Staging<T> {
    slot: Mutex<Slot<T>>,
}

struct Slot<T> {
    value: Option<T>,
    generation: u64,
}

impl<T> Default for Staging<T> {
    fn default() -> Staging<T> {
        Staging {
            slot: Mutex::new(Slot {
                value: None,
                generation: 0,
            }),
        }
    }
}

impl<T> Staging<T> {
    /// Stages `value`, replacing any earlier one.
    pub fn put(&self, value: T) {
        let mut slot = self.lock();
        slot.value = Some(value);
        slot.generation += 1;
    }

    /// Runs `f` on the staged value while holding this lock; empty is `Pick the file again`.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> Result<R, AppError>) -> Result<R, AppError> {
        match self.lock().value.as_ref() {
            Some(value) => f(value),
            None => Err(Self::empty()),
        }
    }

    /// Removes and returns the staged value, so a failed use is never retried with it
    /// and a pick made meanwhile is never erased.
    pub fn take(&self) -> Result<Taken<T>, AppError> {
        let mut slot = self.lock();
        let value = slot.value.take().ok_or_else(Self::empty)?;
        Ok(Taken {
            value,
            generation: slot.generation,
        })
    }

    /// Re-stages a value taken for a use that failed, only when no pick or cancel came since.
    pub fn put_back(&self, taken: Taken<T>) {
        let mut slot = self.lock();
        if slot.generation == taken.generation {
            slot.value = Some(taken.value);
        }
    }

    pub fn clear(&self) {
        let mut slot = self.lock();
        slot.value = None;
        slot.generation += 1;
    }

    fn lock(&self) -> MutexGuard<'_, Slot<T>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn empty() -> AppError {
        AppError::InvalidInput(PICK_AGAIN.into())
    }
}
