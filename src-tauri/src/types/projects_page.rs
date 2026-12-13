use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ProjectRowView;

/// The Projects screen: its rows plus the swatches and the color a new project starts with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectsPage {
    pub rows: Vec<ProjectRowView>,
    pub palette: Vec<String>,
    pub next_color: String,
}
