use serde::{Deserialize, Serialize};

use super::ids::ProjectId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub color: String,
    pub billable_default: bool,
    pub estimate_minutes: Option<i64>,
    pub archived: bool,
}
