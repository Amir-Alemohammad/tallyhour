use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::constants::PICK_AGAIN;
use crate::errors::AppError;

/// Holds one picked value in Rust between preview and commit, so the webview never sees the path.
///
/// Lock order is always staging, then the database; nothing takes them the other way round.
/// `f` in `with` may take the database lock, and no database closure may touch a staging.
pub struct Staging<T> {
    slot: Mutex<Option<T>>,
}

impl<T> Default for Staging<T> {
    fn default() -> Staging<T> {
        Staging {
            slot: Mutex::new(None),
        }
    }
}

impl<T> Staging<T> {
    /// Stages `value`, replacing any earlier one.
    pub fn put(&self, value: T) {
        *self.lock() = Some(value);
    }

    /// Runs `f` on the staged value while holding this lock; empty is `Pick the file again`.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> Result<R, AppError>) -> Result<R, AppError> {
        match self.lock().as_ref() {
            Some(value) => f(value),
            None => Err(Self::empty()),
        }
    }

    /// Removes and returns the staged value, so a failed use is never retried with it
    /// and a pick made meanwhile is never erased.
    pub fn take(&self) -> Result<T, AppError> {
        self.lock().take().ok_or_else(Self::empty)
    }

    /// Re-stages a value taken for a use that failed, unless a newer pick took its place.
    pub fn put_back(&self, value: T) {
        self.lock().get_or_insert(value);
    }

    pub fn clear(&self) {
        self.lock().take();
    }

    fn lock(&self) -> MutexGuard<'_, Option<T>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn empty() -> AppError {
        AppError::InvalidInput(PICK_AGAIN.into())
    }
}
