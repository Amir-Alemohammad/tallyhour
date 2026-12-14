use serde::{Deserialize, Serialize};
use tallyhour_core::types::clockify::DateOrder;
use ts_rs::TS;

use super::FigureRow;

/// What a Clockify import will do, or, with no `date_order`, the question of which order the
/// dates are in (then `order_sample` shows a date and there are no figures).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportPreview {
    pub file_name: String,
    pub date_order: Option<DateOrder>,
    pub order_sample: Option<String>,
    pub figures: Vec<FigureRow>,
    pub new_projects: Vec<String>,
    pub new_tags: Vec<String>,
    /// At most `IMPORT_SKIPPED_SHOWN` lines; `skipped_more` counts the rest.
    pub skipped_lines: Vec<String>,
    pub skipped_more: u32,
    pub import_label: String,
    /// The zone the file is read in, with its offset now: `Asia/Tehran (UTC+03:30)`.
    pub zone_label: String,
    pub can_import: bool,
}
