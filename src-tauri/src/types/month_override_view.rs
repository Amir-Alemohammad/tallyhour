use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One month that uses its own required hours, `year_month` written `YYYY-MM`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MonthOverrideView {
    pub year_month: String,
    pub hours: u32,
}
