use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The time zone in use, as the settings page shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ZoneView {
    /// The saved choice; `None` for the system zone.
    pub choice: Option<String>,
    /// The IANA name of the zone in use.
    pub name: String,
    /// `<name> (UTC±HH:MM)` at the time of the call.
    pub label: String,
    pub is_system: bool,
}
