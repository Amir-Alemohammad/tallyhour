use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The user's answer to "you were away".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum IdleChoice {
    /// Keep the away time on the entry.
    Keep,
    /// Remove the away time and keep the timer running.
    Trim,
    /// Remove the away time and stop the timer when the user left.
    Stop,
}
