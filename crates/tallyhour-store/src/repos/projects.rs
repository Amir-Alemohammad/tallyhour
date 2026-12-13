use rusqlite::{OptionalExtension, Row};
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::project::Project;

use crate::clock::Clock;
use crate::database::Database;
use crate::error::StoreError;

pub struct ProjectRepo<'a> {
    db: &'a Database,
}

impl<'a> ProjectRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        ProjectRepo { db }
    }

    pub fn create(
        &self,
        name: &str,
        color: &str,
        billable_default: bool,
        estimate_minutes: Option<i64>,
    ) -> Result<Project, StoreError> {
        self.db
            .conn()
            .execute(
                "INSERT INTO projects (name, color, billable_default, estimate_minutes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    name,
                    color,
                    billable_default,
                    estimate_minutes,
                    Clock::now_ms(),
                ),
            )
            .map_err(|e| StoreError::duplicate_or_sqlite(e, name))?;
        Ok(Project {
            id: ProjectId(self.db.conn().last_insert_rowid()),
            name: name.to_string(),
            color: color.to_string(),
            billable_default,
            estimate_minutes,
            archived: false,
        })
    }

    pub fn update(&self, project: &Project) -> Result<(), StoreError> {
        let changed = self
            .db
            .conn()
            .execute(
                "UPDATE projects SET name = ?1, color = ?2, billable_default = ?3,
                 estimate_minutes = ?4, archived = ?5 WHERE id = ?6",
                (
                    &project.name,
                    &project.color,
                    project.billable_default,
                    project.estimate_minutes,
                    project.archived,
                    project.id.0,
                ),
            )
            .map_err(|e| StoreError::duplicate_or_sqlite(e, &project.name))?;
        Self::require_changed(changed)
    }

    pub fn set_archived(&self, id: ProjectId, archived: bool) -> Result<(), StoreError> {
        let changed = self.db.conn().execute(
            "UPDATE projects SET archived = ?1 WHERE id = ?2",
            (archived, id.0),
        )?;
        Self::require_changed(changed)
    }

    /// Deletes the project, refusing while any entry references it.
    pub fn delete(&self, id: ProjectId) -> Result<(), StoreError> {
        if self.entry_count(id)? > 0 {
            return Err(StoreError::ProjectHasEntries(id.0));
        }
        let changed = self
            .db
            .conn()
            .execute("DELETE FROM projects WHERE id = ?1", [id.0])
            .map_err(|e| StoreError::project_in_use_or_sqlite(e, id.0))?;
        Self::require_changed(changed)
    }

    pub fn get(&self, id: ProjectId) -> Result<Project, StoreError> {
        self.db
            .conn()
            .query_row(
                "SELECT id, name, color, billable_default, estimate_minutes, archived
                 FROM projects WHERE id = ?1",
                [id.0],
                Self::map_row,
            )
            .optional()?
            .ok_or(StoreError::NotFound)
    }

    pub fn list(&self, include_archived: bool) -> Result<Vec<Project>, StoreError> {
        let mut stmt = self.db.conn().prepare(
            "SELECT id, name, color, billable_default, estimate_minutes, archived
             FROM projects WHERE archived = 0 OR ?1 ORDER BY name COLLATE NOCASE",
        )?;
        let projects = stmt
            .query_map([include_archived], Self::map_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(projects)
    }

    fn entry_count(&self, id: ProjectId) -> Result<i64, StoreError> {
        Ok(self.db.conn().query_row(
            "SELECT COUNT(*) FROM entries WHERE project_id = ?1",
            [id.0],
            |row| row.get(0),
        )?)
    }

    fn require_changed(changed: usize) -> Result<(), StoreError> {
        if changed == 0 {
            Err(StoreError::NotFound)
        } else {
            Ok(())
        }
    }

    fn map_row(row: &Row) -> rusqlite::Result<Project> {
        Ok(Project {
            id: ProjectId(row.get(0)?),
            name: row.get(1)?,
            color: row.get(2)?,
            billable_default: row.get(3)?,
            estimate_minutes: row.get(4)?,
            archived: row.get(5)?,
        })
    }
}
