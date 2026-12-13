use serde::{Serialize, Serializer};
use tallyhour_core::types::clockify_error::ClockifyError;
use tallyhour_core::types::error::CoreError;
use tallyhour_export::types::ExportError;
use tallyhour_store::error::StoreError;

use crate::constants::{
    ERROR_DATABASE, ERROR_DUPLICATE_NAME, ERROR_INTERNAL, ERROR_INVALID_INPUT, ERROR_IO,
    ERROR_NOT_FOUND, ERROR_PROJECT_HAS_ENTRIES,
};
use crate::types::AppErrorPayload;

/// Every failure a command can return to the UI. Serializes as `{ code, message }`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("The name “{0}” is already taken")]
    DuplicateName(String),
    #[error("It has time entries. Archive it instead.")]
    ProjectHasEntries,
    /// The bare message: it is shown to the user as is.
    #[error("{0}")]
    InvalidInput(String),
    #[error("database error: {0}")]
    Database(String),
    #[error("file system error: {0}")]
    Io(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    /// Stable snake_case identifier the UI switches on.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound => ERROR_NOT_FOUND,
            Self::DuplicateName(_) => ERROR_DUPLICATE_NAME,
            Self::ProjectHasEntries => ERROR_PROJECT_HAS_ENTRIES,
            Self::InvalidInput(_) => ERROR_INVALID_INPUT,
            Self::Database(_) => ERROR_DATABASE,
            Self::Io(_) => ERROR_IO,
            Self::Internal(_) => ERROR_INTERNAL,
        }
    }

    pub fn payload(&self) -> AppErrorPayload {
        AppErrorPayload {
            code: self.code().to_string(),
            message: self.to_string(),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.payload().serialize(serializer)
    }
}

impl From<StoreError> for AppError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::NotFound => Self::NotFound,
            StoreError::DuplicateName(name) => Self::DuplicateName(name),
            StoreError::ProjectHasEntries(_) => Self::ProjectHasEntries,
            StoreError::InvalidEntry(message) => Self::InvalidInput(message),
            StoreError::InvalidOverride(_) => Self::InvalidInput(error.to_string()),
            StoreError::InvalidBackup(message) => Self::InvalidInput(message),
            StoreError::Core(core) => Self::from(core),
            StoreError::Sqlite(_) | StoreError::Serde(_) => Self::Database(error.to_string()),
            StoreError::Io(_) => Self::Io(error.to_string()),
        }
    }
}

impl From<CoreError> for AppError {
    fn from(error: CoreError) -> Self {
        match error {
            CoreError::ArithmeticOverflow => Self::Internal(error.to_string()),
            CoreError::InvalidSettings(issue) => Self::InvalidInput(issue.message),
            _ => Self::InvalidInput(error.to_string()),
        }
    }
}

impl From<ExportError> for AppError {
    fn from(error: ExportError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<ClockifyError> for AppError {
    /// Every Clockify refusal is shown to the user as is.
    fn from(error: ClockifyError) -> Self {
        Self::InvalidInput(error.to_string())
    }
}
