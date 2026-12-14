use serde::{Deserialize, Serialize};

/// One choice in the time-zone picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ZoneOption {
    pub name: String,
    pub label: String,
}
