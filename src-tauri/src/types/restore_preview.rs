use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::FigureRow;

/// What a backup holds, and the warning that restoring it replaces everything now in Tallyhour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RestorePreview {
    pub file_name: String,
    pub figures: Vec<FigureRow>,
    pub warning: String,
}
