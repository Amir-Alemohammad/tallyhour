use std::collections::HashMap;

use tallyhour_core::constants::{NO_PROJECT_COLOR, NO_PROJECT_LABEL};
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::tag::Tag;
use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

use crate::errors::AppError;

/// Resolves project and tag ids to display names.
pub struct CatalogLookup {
    projects: HashMap<ProjectId, Project>,
    tags: HashMap<TagId, Tag>,
}

impl CatalogLookup {
    pub fn new(projects: Vec<Project>, tags: Vec<Tag>) -> CatalogLookup {
        CatalogLookup {
            projects: projects.into_iter().map(|p| (p.id, p)).collect(),
            tags: tags.into_iter().map(|t| (t.id, t)).collect(),
        }
    }

    /// Loads every project (archived ones included) and every tag.
    pub fn load(db: &Database) -> Result<CatalogLookup, AppError> {
        let projects = ProjectRepo::new(db).list(true)?;
        let tags = TagRepo::new(db).list()?;
        Ok(CatalogLookup::new(projects, tags))
    }

    /// Name and color; "No project" and its grey for `None` or an unknown id.
    pub fn project(&self, id: Option<ProjectId>) -> (String, String) {
        match id.and_then(|id| self.projects.get(&id)) {
            Some(project) => (project.name.clone(), project.color.clone()),
            None => (NO_PROJECT_LABEL.to_string(), NO_PROJECT_COLOR.to_string()),
        }
    }

    /// The project's name; `None` for an unknown id.
    pub fn find_project(&self, id: ProjectId) -> Option<&str> {
        self.projects.get(&id).map(|project| project.name.as_str())
    }

    /// The tag's name; `None` for an unknown id.
    pub fn find_tag(&self, id: TagId) -> Option<&str> {
        self.tags.get(&id).map(|tag| tag.name.as_str())
    }

    /// Tag names sorted case-insensitively; unknown ids are skipped.
    pub fn tag_names(&self, ids: &[TagId]) -> Vec<String> {
        let mut names: Vec<String> = ids
            .iter()
            .filter_map(|id| self.tags.get(id))
            .map(|tag| tag.name.clone())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        names
    }
}
