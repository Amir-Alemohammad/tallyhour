use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use tallyhour_store::database::Database;

use crate::errors::AppError;
use crate::paths::AppPaths;

/// State managed by Tauri: the one database connection, behind a lock.
pub struct AppState {
    db: Mutex<Database>,
    db_path: PathBuf,
}

impl AppState {
    /// Opens (creating if needed) the database file and applies pending migrations.
    pub fn open(paths: &AppPaths) -> Result<AppState, AppError> {
        let db_path = paths.db_path();
        let mut db = Database::open(&db_path)?;
        db.migrate()?;
        Ok(AppState {
            db: Mutex::new(db),
            db_path,
        })
    }

    /// Where the database file lives.
    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    /// Runs `f` with the database locked. A lock poisoned by a panic in another call is
    /// taken over: SQLite rolled back that call's unfinished transaction when its guard
    /// dropped, so the connection is still valid.
    pub fn with_db<T>(
        &self,
        f: impl FnOnce(&Database) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let db = self.db.lock().unwrap_or_else(PoisonError::into_inner);
        f(&db)
    }
}
