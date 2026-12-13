use std::path::{Path, PathBuf};

use crate::constants::{DATA_DIR_NAME, DB_FILE_NAME};

/// The data folder and the database file inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    data_dir: PathBuf,
}

impl AppPaths {
    /// Uses `override_dir` when it is absolute, otherwise `system_data_dir/tallyhour`.
    pub fn resolve(system_data_dir: &Path, override_dir: Option<PathBuf>) -> AppPaths {
        let data_dir = override_dir
            .filter(|dir| dir.is_absolute())
            .unwrap_or_else(|| system_data_dir.join(DATA_DIR_NAME));
        AppPaths { data_dir }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE_NAME)
    }
}
