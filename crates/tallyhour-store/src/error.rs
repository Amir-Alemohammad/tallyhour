use rusqlite::ErrorCode;
use tallyhour_core::types::error::CoreError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("name already exists: {0}")]
    DuplicateName(String),
    #[error("project {0} still has time entries")]
    ProjectHasEntries(i64),
    #[error("invalid entry: {0}")]
    InvalidEntry(String),
    #[error("month override of {0} hours is out of range")]
    InvalidOverride(u32),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    InvalidBackup(String),
    #[error("record not found")]
    NotFound,
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error(transparent)]
    Core(#[from] CoreError),
}

impl StoreError {
    /// Maps a UNIQUE constraint failure to `DuplicateName(name)`; other errors pass through.
    pub fn duplicate_or_sqlite(error: rusqlite::Error, name: &str) -> StoreError {
        match &error {
            rusqlite::Error::SqliteFailure(failure, _)
                if failure.code == ErrorCode::ConstraintViolation
                    && failure.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
            {
                StoreError::DuplicateName(name.to_string())
            }
            _ => StoreError::Sqlite(error),
        }
    }

    /// Maps a FOREIGN KEY constraint failure to `ProjectHasEntries(id)`; other errors pass through.
    pub fn project_in_use_or_sqlite(error: rusqlite::Error, project_id: i64) -> StoreError {
        match &error {
            rusqlite::Error::SqliteFailure(failure, _)
                if failure.code == ErrorCode::ConstraintViolation
                    && failure.extended_code.get()
                        == rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
            {
                StoreError::ProjectHasEntries(project_id)
            }
            _ => StoreError::Sqlite(error),
        }
    }
}
