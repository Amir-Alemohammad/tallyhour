use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What the idle dialog shows about one away period of the running entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IdlePromptView {
    /// Numbers the prompts of one run, rising; the answer names it, so it cannot reach a
    /// later prompt. `0` is the settings preview, which is never answered.
    pub prompt_id: i64,
    pub entry_id: i64,
    /// The start of that entry when the prompt was made (ids are reused after a discard).
    pub entry_start_ms: i64,
    pub away_minutes: i64,
    /// `12 min`, `1 h 30 min` or `2 h`.
    pub away_label: String,
    /// `14:20` on the day of the return, else `Tue, Dec 8 18:05`.
    pub since_label: String,
    pub project_name: String,
}
