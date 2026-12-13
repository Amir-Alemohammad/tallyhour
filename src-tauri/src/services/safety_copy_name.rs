use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

use crate::constants::{SAFETY_COPY_ATTEMPTS, SAFETY_COPY_EXTENSION, SAFETY_COPY_STEM};

/// Where a restore copies the current database first.
pub struct SafetyCopyName;

impl SafetyCopyName {
    /// Beside the database file: `tallyhour-before-restore-2026-12-13_101500.db` on attempt 1,
    /// then `…_101500-2.db`, `…_101500-3.db` for a name already taken (a second restore in the
    /// same second, or in an hour repeated when clocks went back).
    pub fn beside(db_path: &Path, local: NaiveDateTime, attempt: u32) -> PathBuf {
        let stem = local.format(SAFETY_COPY_STEM);
        let name = match attempt {
            0 | 1 => format!("{stem}{SAFETY_COPY_EXTENSION}"),
            n => format!("{stem}-{n}{SAFETY_COPY_EXTENSION}"),
        };
        match db_path.parent() {
            Some(dir) => dir.join(name),
            None => PathBuf::from(name),
        }
    }

    /// Every name a restore tries, in order.
    pub fn candidates(db_path: &Path, local: NaiveDateTime) -> impl Iterator<Item = PathBuf> + '_ {
        (1..=SAFETY_COPY_ATTEMPTS).map(move |attempt| Self::beside(db_path, local, attempt))
    }
}
