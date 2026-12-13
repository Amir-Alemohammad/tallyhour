use std::collections::HashSet;

use tallyhour_core::types::import_plan::ImportKey;
use tallyhour_core::types::project::Project;
use tallyhour_core::types::tag::Tag;

/// What an import plans against: the entries already in the rows' range, and the catalog with
/// archived projects.
#[derive(Debug, Clone)]
pub struct ImportSnapshot {
    pub keys: HashSet<ImportKey>,
    pub projects: Vec<Project>,
    pub tags: Vec<Tag>,
}
