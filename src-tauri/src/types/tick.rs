use chrono::NaiveDateTime;

use super::{IdlePeriod, Notice, TrackingSnapshot, TrayChange};

/// Everything one tick of the tracking loop looks at.
#[derive(Debug, Clone)]
pub struct TickInput {
    pub now_ms: i64,
    pub local_now: NaiveDateTime,
    pub snapshot: TrackingSnapshot,
    /// `None` when there is no idle source (sleep gaps still count).
    pub idle_ms: Option<u64>,
    /// An idle prompt is waiting for the user's answer.
    pub prompt_open: bool,
}

/// What one tick asks the adapters to do.
#[derive(Debug, Clone, PartialEq)]
pub struct TickOutput {
    pub tray: Vec<TrayChange>,
    pub notices: Vec<Notice>,
    pub idle: Option<IdlePeriod>,
}
