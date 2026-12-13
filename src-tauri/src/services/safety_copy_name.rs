use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;

use crate::constants::SAFETY_COPY_FORMAT;

/// Where a restore copies the current database first.
pub struct SafetyCopyName;

impl SafetyCopyName {
    /// `<dir>/tallyhour-before-restore-2026-12-13_101500.db`, beside the database file.
    pub fn beside(db_path: &Path, local: NaiveDateTime) -> PathBuf {
        let name = local.format(SAFETY_COPY_FORMAT).to_string();
        match db_path.parent() {
            Some(dir) => dir.join(name),
            None => PathBuf::from(name),
        }
    }
}
