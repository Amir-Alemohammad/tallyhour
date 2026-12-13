use tallyhour_core::name_key::NameKey;
use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

use super::input_rules::InputRules;
use super::project_name_guard::ProjectNameGuard;
use super::project_palette::ProjectPalette;
use crate::constants::{EMPTY_PROJECT_NAME, EMPTY_TAG_NAME};
use crate::errors::AppError;
use crate::types::{ProjectView, TagView};

/// Lists projects and tags, and creates them from the tracker.
pub struct CatalogService<'a> {
    db: &'a Database,
}

impl<'a> CatalogService<'a> {
    pub fn new(db: &'a Database) -> CatalogService<'a> {
        CatalogService { db }
    }

    pub fn projects(&self, include_archived: bool) -> Result<Vec<ProjectView>, AppError> {
        let projects = ProjectRepo::new(self.db).list(include_archived)?;
        Ok(projects.iter().map(ProjectView::from).collect())
    }

    pub fn tags(&self) -> Result<Vec<TagView>, AppError> {
        let tags = TagRepo::new(self.db).list()?;
        Ok(tags.iter().map(TagView::from).collect())
    }

    /// Quick create: billable by default, no estimate, the next palette color.
    pub fn create_project(&self, name: &str) -> Result<ProjectView, AppError> {
        let name = InputRules::required(name, EMPTY_PROJECT_NAME)?;
        ProjectNameGuard::new(self.db).ensure_free(name, None)?;
        let color = ProjectPalette::next(self.db)?;
        let project = ProjectRepo::new(self.db).create(name, color, true, None)?;
        Ok(ProjectView::from(&project))
    }

    /// Returns the tag already named so (ignoring case), or creates it.
    /// `NameKey` folds Unicode case while SQLite `NOCASE` folds only ASCII, so this
    /// lookup is the stricter check and the UNIQUE index can never fire first for an
    /// ASCII-case duplicate.
    pub fn create_tag(&self, name: &str) -> Result<TagView, AppError> {
        let name = InputRules::required(name, EMPTY_TAG_NAME)?;
        let repo = TagRepo::new(self.db);
        let key = NameKey::of(name);
        let existing = repo
            .list()?
            .into_iter()
            .find(|tag| NameKey::of(&tag.name) == key);
        let tag = match existing {
            Some(tag) => tag,
            None => repo.create(name)?,
        };
        Ok(TagView::from(&tag))
    }
}
