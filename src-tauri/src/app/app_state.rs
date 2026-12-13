use std::sync::Mutex;

use tallyhour_store::database::Database;

use crate::constants::POISONED_DB_LOCK;
use crate::errors::AppError;
use crate::paths::AppPaths;

/// State managed by Tauri: the one database connection, behind a lock.
pub struct AppState {
    db: Mutex<Database>,
}

impl AppState {
    /// Opens (creating if needed) the database file and applies pending migrations.
    pub fn open(paths: &AppPaths) -> Result<AppState, AppError> {
        let mut db = Database::open(&paths.db_path())?;
        db.migrate()?;
        Ok(AppState { db: Mutex::new(db) })
    }

    /// Runs `f` with the database locked. A poisoned lock is an `Internal` error.
    pub fn with_db<T>(
        &self,
        f: impl FnOnce(&Database) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let db = self
            .db
            .lock()
            .map_err(|_| AppError::Internal(POISONED_DB_LOCK.to_string()))?;
        f(&db)
    }
}
