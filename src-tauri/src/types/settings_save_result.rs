use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{FieldError, SettingsForm};

/// The stored form after a save, and the refusal when nothing was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsSaveResult {
    pub form: SettingsForm,
    pub error: Option<FieldError>,
}
