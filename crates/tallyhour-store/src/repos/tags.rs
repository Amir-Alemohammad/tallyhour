use rusqlite::Row;
use tallyhour_core::types::ids::TagId;
use tallyhour_core::types::tag::Tag;

use crate::database::Database;
use crate::error::StoreError;

pub struct TagRepo<'a> {
    db: &'a Database,
}

impl<'a> TagRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        TagRepo { db }
    }

    pub fn create(&self, name: &str) -> Result<Tag, StoreError> {
        self.db
            .conn()
            .execute("INSERT INTO tags (name) VALUES (?1)", [name])
            .map_err(|e| StoreError::duplicate_or_sqlite(e, name))?;
        Ok(Tag {
            id: TagId(self.db.conn().last_insert_rowid()),
            name: name.to_string(),
        })
    }

    /// Removes the tag; `entry_tags` rows cascade, entries survive.
    pub fn delete(&self, id: TagId) -> Result<(), StoreError> {
        let changed = self
            .db
            .conn()
            .execute("DELETE FROM tags WHERE id = ?1", [id.0])?;
        if changed == 0 {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Tag>, StoreError> {
        let mut stmt = self
            .db
            .conn()
            .prepare("SELECT id, name FROM tags ORDER BY name COLLATE NOCASE")?;
        let tags = stmt
            .query_map([], Self::map_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tags)
    }

    fn map_row(row: &Row) -> rusqlite::Result<Tag> {
        Ok(Tag {
            id: TagId(row.get(0)?),
            name: row.get(1)?,
        })
    }
}
