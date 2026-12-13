use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One line of the grouped summary table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupView {
    pub key: String,
    pub name: String,
    pub color: String,
    pub sub: String,
    pub hours: String,
    /// One decimal with a trailing `%`.
    pub share: String,
    pub value: String,
}
