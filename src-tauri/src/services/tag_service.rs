use tallyhour_core::types::ids::TagId;
use tallyhour_store::database::Database;
use tallyhour_store::repos::tags::TagRepo;

use crate::errors::AppError;
use crate::types::TagRowView;

/// The Tags tab: tags with their entry counts, and delete.
pub struct TagService<'a> {
    db: &'a Database,
}

impl<'a> TagService<'a> {
    pub fn new(db: &'a Database) -> TagService<'a> {
        TagService { db }
    }

    pub fn rows(&self) -> Result<Vec<TagRowView>, AppError> {
        let repo = TagRepo::new(self.db);
        let counts = repo.entry_counts()?;
        Ok(repo
            .list()?
            .iter()
            .map(|tag| TagRowView {
                id: tag.id.0,
                name: tag.name.clone(),
                entry_count: counts.get(&tag.id).copied().unwrap_or(0),
            })
            .collect())
    }

    /// Entries keep existing; they just lose the tag.
    pub fn delete(&self, id: i64) -> Result<(), AppError> {
        Ok(TagRepo::new(self.db).delete(TagId(id))?)
    }
}
