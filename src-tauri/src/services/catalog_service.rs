use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

use crate::constants::{EMPTY_PROJECT_NAME, EMPTY_TAG_NAME, PROJECT_PALETTE};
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
        let name = Self::required(name, EMPTY_PROJECT_NAME)?;
        let repo = ProjectRepo::new(self.db);
        let color = PROJECT_PALETTE[repo.list(true)?.len() % PROJECT_PALETTE.len()];
        let project = repo.create(name, color, true, None)?;
        Ok(ProjectView::from(&project))
    }

    /// Returns the tag already named so (ignoring case), or creates it.
    pub fn create_tag(&self, name: &str) -> Result<TagView, AppError> {
        let name = Self::required(name, EMPTY_TAG_NAME)?;
        let repo = TagRepo::new(self.db);
        let existing = repo
            .list()?
            .into_iter()
            .find(|tag| tag.name.to_lowercase() == name.to_lowercase());
        let tag = match existing {
            Some(tag) => tag,
            None => repo.create(name)?,
        };
        Ok(TagView::from(&tag))
    }

    /// The trimmed name, or `InvalidInput(empty_message)` when nothing is left.
    fn required<'n>(name: &'n str, empty_message: &str) -> Result<&'n str, AppError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::InvalidInput(empty_message.to_string()));
        }
        Ok(name)
    }
}
