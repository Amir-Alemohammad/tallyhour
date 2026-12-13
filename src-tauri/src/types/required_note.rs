use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The Required tile's note; `month` (`YYYY-MM`) is set only for a whole single month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RequiredNote {
    pub text: String,
    pub month: Option<String>,
    pub month_label: Option<String>,
    pub hours: u32,
    pub overridden: bool,
}
