use serde::{Deserialize, Serialize};
use tallyhour_core::types::{Currency, Overtime, PayMode, Rounding};
use ts_rs::TS;

/// The settings screen's fields, numbers and times as typed text. It has no theme:
/// the theme has its own commands, so saving the form never undoes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsForm {
    pub pay_mode: PayMode,
    pub currency: Currency,
    pub amount: String,
    pub required_hours: String,
    pub overtime: Overtime,
    pub deduct_missing: bool,
    pub rounding: Rounding,
    pub your_name: String,
    pub manager_name: String,
    pub idle_prompt: bool,
    pub idle_minutes: String,
    pub start_reminder: bool,
    pub reminder_time: String,
    pub long_timer_warning: bool,
    pub long_timer_hours: String,
    pub show_in_top_bar: bool,
}
