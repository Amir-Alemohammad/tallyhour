use serde::{Deserialize, Serialize};
use tallyhour_core::types::{SettingsField, SettingsIssue};
use ts_rs::TS;

/// A refused settings field and the message to show under it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldError {
    pub field: SettingsField,
    pub message: String,
}

impl From<SettingsIssue> for FieldError {
    fn from(issue: SettingsIssue) -> Self {
        FieldError {
            field: issue.field,
            message: issue.message,
        }
    }
}
