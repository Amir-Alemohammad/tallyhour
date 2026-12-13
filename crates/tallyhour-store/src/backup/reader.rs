use std::collections::HashMap;

use rusqlite::Row;

use crate::constants::{BACKUP_APP, BACKUP_KIND, BACKUP_SCHEMA};
use crate::database::Database;
use crate::error::StoreError;
use crate::types::backup::{
    BackupDocument, BackupEntry, BackupMonthOverride, BackupProject, BackupSetting, BackupTag,
};

/// Reads a snapshot of every table, rows ordered by their key, inside one
/// read transaction so the tables agree with each other.
pub struct BackupReader<'a> {
    db: &'a Database,
}

impl<'a> BackupReader<'a> {
    pub fn new(db: &'a Database) -> Self {
        BackupReader { db }
    }

    /// Do not call this inside a transaction: it opens its own, and SQLite
    /// refuses to nest them.
    pub fn snapshot(&self, now_ms: i64) -> Result<BackupDocument, StoreError> {
        let tx = self.db.conn().unchecked_transaction()?;
        let doc = self.document(now_ms)?;
        tx.commit()?;
        Ok(doc)
    }

    fn document(&self, now_ms: i64) -> Result<BackupDocument, StoreError> {
        Ok(BackupDocument {
            app: BACKUP_APP.to_string(),
            kind: BACKUP_KIND.to_string(),
            schema: BACKUP_SCHEMA,
            db_version: self.db.applied_version()?,
            created_at_utc_ms: now_ms,
            projects: self.projects()?,
            tags: self.tags()?,
            entries: self.entries()?,
            settings: self.settings()?,
            month_overrides: self.month_overrides()?,
        })
    }

    fn projects(&self) -> Result<Vec<BackupProject>, StoreError> {
        self.rows(
            "SELECT id, name, color, billable_default, estimate_minutes, archived, created_at
             FROM projects ORDER BY id",
            |row| {
                Ok(BackupProject {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    billable_default: row.get(3)?,
                    estimate_minutes: row.get(4)?,
                    archived: row.get(5)?,
                    created_at: row.get(6)?,
                })
            },
        )
    }

    fn tags(&self) -> Result<Vec<BackupTag>, StoreError> {
        self.rows("SELECT id, name FROM tags ORDER BY id", |row| {
            Ok(BackupTag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })
    }

    fn entries(&self) -> Result<Vec<BackupEntry>, StoreError> {
        let mut entries = self.rows(
            "SELECT id, description, project_id, billable, start_utc, end_utc, created_at, updated_at
             FROM entries ORDER BY id",
            |row| {
                Ok(BackupEntry {
                    id: row.get(0)?,
                    description: row.get(1)?,
                    project_id: row.get(2)?,
                    billable: row.get(3)?,
                    start_utc: row.get(4)?,
                    end_utc: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    tag_ids: vec![],
                })
            },
        )?;
        let mut tag_ids = self.tag_ids_by_entry()?;
        for entry in &mut entries {
            entry.tag_ids = tag_ids.remove(&entry.id).unwrap_or_default();
        }
        Ok(entries)
    }

    /// Every entry's tag ids in one query, each list ordered by tag id.
    fn tag_ids_by_entry(&self) -> Result<HashMap<i64, Vec<i64>>, StoreError> {
        let pairs: Vec<(i64, i64)> = self.rows(
            "SELECT entry_id, tag_id FROM entry_tags ORDER BY entry_id, tag_id",
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let mut by_entry: HashMap<i64, Vec<i64>> = HashMap::new();
        for (entry_id, tag_id) in pairs {
            by_entry.entry(entry_id).or_default().push(tag_id);
        }
        Ok(by_entry)
    }

    fn settings(&self) -> Result<Vec<BackupSetting>, StoreError> {
        self.rows("SELECT key, value FROM settings ORDER BY key", |row| {
            Ok(BackupSetting {
                key: row.get(0)?,
                value: row.get(1)?,
            })
        })
    }

    fn month_overrides(&self) -> Result<Vec<BackupMonthOverride>, StoreError> {
        self.rows(
            "SELECT year_month, required_hours FROM month_overrides ORDER BY year_month",
            |row| {
                Ok(BackupMonthOverride {
                    year_month: row.get(0)?,
                    required_hours: row.get(1)?,
                })
            },
        )
    }

    fn rows<T>(
        &self,
        sql: &str,
        map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, StoreError> {
        let mut stmt = self.db.conn().prepare(sql)?;
        let rows = stmt.query_map([], map)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}
