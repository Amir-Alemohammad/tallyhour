use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A period as the UI sends it: both ends written `YYYY-MM-DD`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PeriodInput {
    pub start: String,
    pub end: String,
}
