use serde::{Deserialize, Serialize};

/// The settings form field a validation problem belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum SettingsField {
    Amount,
    RequiredHours,
    IdleMinutes,
    LongTimerHours,
    ReminderTime,
}

/// One validation problem: the field to flag and the message shown under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsIssue {
    pub field: SettingsField,
    pub message: String,
}

impl SettingsIssue {
    pub fn new(field: SettingsField, message: impl Into<String>) -> Self {
        Self {
            field,
            message: message.into(),
        }
    }
}
