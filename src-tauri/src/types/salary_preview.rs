use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The salary statement lines of one period, already formatted for display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SalaryPreview {
    pub period_label: String,
    pub worked: String,
    pub required: String,
    pub hourly_rate: String,
    pub regular_label: String,
    pub regular_pay: String,
    pub overtime_hours: String,
    pub overtime_factor: String,
    pub overtime_pay: String,
    pub total: String,
}
