use serde::{Deserialize, Serialize};
use ts_rs::TS;

use tallyhour_core::types::project::Project;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectView {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub billable_default: bool,
    pub archived: bool,
}

impl From<&Project> for ProjectView {
    fn from(project: &Project) -> Self {
        ProjectView {
            id: project.id.0,
            name: project.name.clone(),
            color: project.color.clone(),
            billable_default: project.billable_default,
            archived: project.archived,
        }
    }
}
