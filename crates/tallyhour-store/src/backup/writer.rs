use rusqlite::Connection;

use crate::constants::SETTINGS_KEY_APP;
use crate::error::StoreError;
use crate::types::backup::BackupDocument;

/// Empties every data table and writes a backup's rows back with their ids.
/// The caller owns the transaction.
pub struct BackupWriter<'c> {
    conn: &'c Connection,
}

impl<'c> BackupWriter<'c> {
    pub fn new(conn: &'c Connection) -> Self {
        BackupWriter { conn }
    }

    /// Deletes children before parents, so `ON DELETE RESTRICT` never fires.
    pub fn clear(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "DELETE FROM entry_tags; DELETE FROM entries; DELETE FROM tags;
             DELETE FROM projects; DELETE FROM settings; DELETE FROM month_overrides;",
        )?;
        Ok(())
    }

    /// Inserts parents before children. Plain `INSERT` everywhere, so a
    /// duplicate (such as a repeated tag id) is a constraint failure.
    pub fn insert(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        self.projects(doc)?;
        self.tags(doc)?;
        self.entries(doc)?;
        self.entry_tags(doc)?;
        self.settings(doc)?;
        self.month_overrides(doc)
    }

    fn projects(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self.conn.prepare(
            "INSERT INTO projects (id, name, color, billable_default, estimate_minutes, archived, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        for p in &doc.projects {
            stmt.execute((
                p.id,
                &p.name,
                &p.color,
                p.billable_default,
                p.estimate_minutes,
                p.archived,
                p.created_at,
            ))?;
        }
        Ok(())
    }

    fn tags(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("INSERT INTO tags (id, name) VALUES (?1, ?2)")?;
        for tag in &doc.tags {
            stmt.execute((tag.id, &tag.name))?;
        }
        Ok(())
    }

    fn entries(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self.conn.prepare(
            "INSERT INTO entries (id, description, project_id, billable, start_utc, end_utc, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?;
        for e in &doc.entries {
            stmt.execute((
                e.id,
                &e.description,
                e.project_id,
                e.billable,
                e.start_utc,
                e.end_utc,
                e.created_at,
                e.updated_at,
            ))?;
        }
        Ok(())
    }

    fn entry_tags(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("INSERT INTO entry_tags (entry_id, tag_id) VALUES (?1, ?2)")?;
        for entry in &doc.entries {
            for tag_id in &entry.tag_ids {
                stmt.execute((entry.id, tag_id))?;
            }
        }
        Ok(())
    }

    /// Only the `app` row is written; any other key is dropped.
    fn settings(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("INSERT INTO settings (key, value) VALUES (?1, ?2)")?;
        for setting in doc.settings.iter().filter(|s| s.key == SETTINGS_KEY_APP) {
            stmt.execute((&setting.key, &setting.value))?;
        }
        Ok(())
    }

    fn month_overrides(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let mut stmt = self
            .conn
            .prepare("INSERT INTO month_overrides (year_month, required_hours) VALUES (?1, ?2)")?;
        for month in &doc.month_overrides {
            stmt.execute((&month.year_month, month.required_hours))?;
        }
        Ok(())
    }
}
