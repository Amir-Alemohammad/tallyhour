use tallyhour_core::name_key::NameKey;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::project::Project;
use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;

use crate::errors::AppError;

/// Refuses a project name another project already has by `NameKey`. The database's
/// `NOCASE` folds only ASCII, so this catches the Unicode-case twins it lets through.
pub struct ProjectNameGuard<'a> {
    db: &'a Database,
}

impl<'a> ProjectNameGuard<'a> {
    pub fn new(db: &'a Database) -> ProjectNameGuard<'a> {
        ProjectNameGuard { db }
    }

    /// `Ok` when no project other than `except` has the name.
    pub fn ensure_free(&self, name: &str, except: Option<ProjectId>) -> Result<(), AppError> {
        let key = NameKey::of(name);
        let taken = ProjectRepo::new(self.db)
            .list(true)?
            .iter()
            .any(|project| Some(project.id) != except && NameKey::of(&project.name) == key);
        if taken {
            return Err(AppError::DuplicateName(name.to_string()));
        }
        Ok(())
    }

    /// As `ensure_free` for an edit of `existing`. Keeping the name, or changing only its
    /// case or outer blanks, is always allowed, so a Unicode twin stored before this guard
    /// existed can still be edited.
    pub fn ensure_rename_free(&self, name: &str, existing: &Project) -> Result<(), AppError> {
        if NameKey::of(name) == NameKey::of(&existing.name) {
            return Ok(());
        }
        self.ensure_free(name, Some(existing.id))
    }
}
