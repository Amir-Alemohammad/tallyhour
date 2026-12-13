use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, Row};
use tallyhour_core::constants::{MILLIS_PER_MINUTE, MILLIS_PER_MINUTE_HALF};
use tallyhour_core::types::entry::{EntryDraft, TimeEntry};
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::import_plan::ImportKey;

use crate::clock::Clock;
use crate::constants::ENTRY_COLUMNS;
use crate::database::Database;
use crate::error::StoreError;

pub struct EntryRepo<'a> {
    db: &'a Database,
}

impl<'a> EntryRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        EntryRepo { db }
    }

    /// Inserts a finished entry. Open drafts are rejected: use `start_timer`.
    pub fn create(&self, draft: &EntryDraft) -> Result<TimeEntry, StoreError> {
        let end = Self::finished_end(draft)?;
        let tx = self.db.conn().unchecked_transaction()?;
        let id = Self::insert(&tx, draft, Some(end))?;
        let entry = Self::fetch(&tx, id)?;
        tx.commit()?;
        Ok(entry)
    }

    /// Replaces the entry's fields and tags. Only the running entry may stay open.
    pub fn update(&self, id: EntryId, draft: &EntryDraft) -> Result<TimeEntry, StoreError> {
        let tx = self.db.conn().unchecked_transaction()?;
        let existing = Self::fetch(&tx, id)?;
        let end = match draft.end_utc_ms {
            Some(_) => Some(Self::finished_end(draft)?),
            None if existing.end_utc_ms.is_none() => None,
            None => return Err(Self::open_rejected()),
        };
        tx.execute(
            "UPDATE entries SET description = ?1, project_id = ?2, billable = ?3,
             start_utc = ?4, end_utc = ?5, updated_at = ?6 WHERE id = ?7",
            (
                &draft.description,
                draft.project_id.map(|p| p.0),
                draft.billable,
                draft.start_utc_ms,
                end,
                Clock::now_ms(),
                id.0,
            ),
        )?;
        Self::replace_tags(&tx, id.0, &draft.tag_ids)?;
        let entry = Self::fetch(&tx, id)?;
        tx.commit()?;
        Ok(entry)
    }

    pub fn delete(&self, id: EntryId) -> Result<(), StoreError> {
        let changed = self
            .db
            .conn()
            .execute("DELETE FROM entries WHERE id = ?1", [id.0])?;
        if changed == 0 {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }

    pub fn get(&self, id: EntryId) -> Result<TimeEntry, StoreError> {
        Self::fetch(self.db.conn(), id)
    }

    /// Entries whose start is in `[from_utc_ms, to_utc_ms)`, newest first.
    /// For a report, pass `PeriodRange::utc_bounds(period)`: that range is wider than
    /// the local period, and `ReportRows` re-filters the entries by local date.
    pub fn list_between(
        &self,
        from_utc_ms: i64,
        to_utc_ms: i64,
    ) -> Result<Vec<TimeEntry>, StoreError> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {ENTRY_COLUMNS} FROM entries
             WHERE start_utc >= ?1 AND start_utc < ?2 ORDER BY start_utc DESC, id DESC"
        ))?;
        let mut entries = stmt
            .query_map([from_utc_ms, to_utc_ms], Self::map_row)?
            .collect::<Result<Vec<_>, _>>()?;
        let mut tags = Self::load_tags_between(conn, from_utc_ms, to_utc_ms)?;
        for entry in &mut entries {
            entry.tag_ids = tags.remove(&entry.id.0).unwrap_or_default();
        }
        Ok(entries)
    }

    /// What makes each finished entry starting in `[from_utc_ms, to_utc_ms)` the
    /// same as an imported row; a running entry is left out.
    pub fn keys_between(
        &self,
        from_utc_ms: i64,
        to_utc_ms: i64,
    ) -> Result<HashSet<ImportKey>, StoreError> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare(
            "SELECT start_utc, end_utc, description FROM entries
             WHERE end_utc IS NOT NULL AND start_utc >= ?1 AND start_utc < ?2",
        )?;
        let keys = stmt
            .query_map([from_utc_ms, to_utc_ms], |row| {
                Ok(ImportKey {
                    start_utc_ms: row.get(0)?,
                    end_utc_ms: row.get(1)?,
                    description: row.get(2)?,
                })
            })?
            .collect::<Result<HashSet<_>, _>>()?;
        Ok(keys)
    }

    /// Every entry, the running one included.
    pub fn count(&self) -> Result<i64, StoreError> {
        let count = self
            .db
            .conn()
            .query_row("SELECT COUNT(*) FROM entries", [], |row| row.get(0))?;
        Ok(count)
    }

    /// `MIN(start_utc)` over finished entries; a running entry is ignored so a
    /// forgotten timer cannot make older history look endless.
    pub fn earliest_start(&self) -> Result<Option<i64>, StoreError> {
        let earliest = self.db.conn().query_row(
            "SELECT MIN(start_utc) FROM entries WHERE end_utc IS NOT NULL",
            [],
            |row| row.get(0),
        )?;
        Ok(earliest)
    }

    /// Finished minutes per project, each entry rounded half up before summing.
    /// Running and project-less entries are left out.
    pub fn minutes_by_project(&self) -> Result<HashMap<ProjectId, i64>, StoreError> {
        let conn = self.db.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT project_id, SUM((end_utc - start_utc + {MILLIS_PER_MINUTE_HALF}) / {MILLIS_PER_MINUTE})
             FROM entries WHERE end_utc IS NOT NULL AND project_id IS NOT NULL
             GROUP BY project_id"
        ))?;
        let rows = stmt.query_map([], |row| {
            Ok((ProjectId(row.get(0)?), row.get::<_, i64>(1)?))
        })?;
        Ok(rows.collect::<Result<HashMap<_, _>, _>>()?)
    }

    /// The finished entry with the greatest start (ties: the greatest id); a running entry is ignored.
    pub fn latest_finished(&self) -> Result<Option<TimeEntry>, StoreError> {
        let conn = self.db.conn();
        let entry = conn
            .query_row(
                &format!(
                    "SELECT {ENTRY_COLUMNS} FROM entries WHERE end_utc IS NOT NULL
                     ORDER BY start_utc DESC, id DESC LIMIT 1"
                ),
                [],
                Self::map_row,
            )
            .optional()?;
        entry.map(|e| Self::with_tags(conn, e)).transpose()
    }

    pub fn running(&self) -> Result<Option<TimeEntry>, StoreError> {
        Self::fetch_running(self.db.conn())
    }

    /// Stops any running entry at `now_ms`, then inserts a new open entry starting at
    /// `now_ms`. The draft's own `start_utc_ms` and `end_utc_ms` are ignored.
    pub fn start_timer(&self, draft: &EntryDraft, now_ms: i64) -> Result<TimeEntry, StoreError> {
        let tx = self.db.conn().unchecked_transaction()?;
        Self::stop_running(&tx, now_ms)?;
        let started = EntryDraft {
            start_utc_ms: now_ms,
            end_utc_ms: None,
            ..draft.clone()
        };
        let id = Self::insert(&tx, &started, None)?;
        let entry = Self::fetch(&tx, id)?;
        tx.commit()?;
        Ok(entry)
    }

    /// Stops the running entry at `max(start, now_ms)`; `None` when nothing runs.
    pub fn stop_timer(&self, now_ms: i64) -> Result<Option<TimeEntry>, StoreError> {
        let tx = self.db.conn().unchecked_transaction()?;
        let stopped = Self::stop_running(&tx, now_ms)?;
        tx.commit()?;
        Ok(stopped)
    }

    /// Deletes the running entry; true when one existed.
    pub fn discard_running(&self) -> Result<bool, StoreError> {
        let changed = self
            .db
            .conn()
            .execute("DELETE FROM entries WHERE end_utc IS NULL", [])?;
        Ok(changed > 0)
    }

    fn finished_end(draft: &EntryDraft) -> Result<i64, StoreError> {
        let end = draft.end_utc_ms.ok_or_else(Self::open_rejected)?;
        if end < draft.start_utc_ms {
            return Err(StoreError::InvalidEntry(
                "end time is before start time".to_string(),
            ));
        }
        Ok(end)
    }

    fn open_rejected() -> StoreError {
        StoreError::InvalidEntry("entry has no end time; use the timer to run one".to_string())
    }

    /// Inserts one entry and its tags on `conn`, which may be a caller's transaction.
    pub(crate) fn insert(
        conn: &Connection,
        draft: &EntryDraft,
        end: Option<i64>,
    ) -> Result<EntryId, StoreError> {
        let now = Clock::now_ms();
        conn.execute(
            "INSERT INTO entries (description, project_id, billable, start_utc, end_utc, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            (
                &draft.description,
                draft.project_id.map(|p| p.0),
                draft.billable,
                draft.start_utc_ms,
                end,
                now,
            ),
        )?;
        let id = conn.last_insert_rowid();
        Self::replace_tags(conn, id, &draft.tag_ids)?;
        Ok(EntryId(id))
    }

    fn stop_running(conn: &Connection, now_ms: i64) -> Result<Option<TimeEntry>, StoreError> {
        let Some(mut running) = Self::fetch_running(conn)? else {
            return Ok(None);
        };
        let end = now_ms.max(running.start_utc_ms);
        conn.execute(
            "UPDATE entries SET end_utc = ?1, updated_at = ?2 WHERE id = ?3",
            (end, Clock::now_ms(), running.id.0),
        )?;
        running.end_utc_ms = Some(end);
        Ok(Some(running))
    }

    fn replace_tags(conn: &Connection, entry_id: i64, tags: &[TagId]) -> Result<(), StoreError> {
        conn.execute("DELETE FROM entry_tags WHERE entry_id = ?1", [entry_id])?;
        let mut stmt =
            conn.prepare("INSERT OR IGNORE INTO entry_tags (entry_id, tag_id) VALUES (?1, ?2)")?;
        for tag in tags {
            stmt.execute([entry_id, tag.0])?;
        }
        Ok(())
    }

    fn fetch(conn: &Connection, id: EntryId) -> Result<TimeEntry, StoreError> {
        let entry = conn
            .query_row(
                &format!("SELECT {ENTRY_COLUMNS} FROM entries WHERE id = ?1"),
                [id.0],
                Self::map_row,
            )
            .optional()?;
        Self::with_tags(conn, entry.ok_or(StoreError::NotFound)?)
    }

    fn fetch_running(conn: &Connection) -> Result<Option<TimeEntry>, StoreError> {
        let entry = conn
            .query_row(
                &format!("SELECT {ENTRY_COLUMNS} FROM entries WHERE end_utc IS NULL"),
                [],
                Self::map_row,
            )
            .optional()?;
        entry.map(|e| Self::with_tags(conn, e)).transpose()
    }

    fn with_tags(conn: &Connection, mut entry: TimeEntry) -> Result<TimeEntry, StoreError> {
        entry.tag_ids = Self::load_tags(conn, entry.id)?;
        Ok(entry)
    }

    fn load_tags(conn: &Connection, id: EntryId) -> Result<Vec<TagId>, StoreError> {
        let mut stmt =
            conn.prepare("SELECT tag_id FROM entry_tags WHERE entry_id = ?1 ORDER BY tag_id")?;
        let tags = stmt
            .query_map([id.0], |row| Ok(TagId(row.get(0)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tags)
    }

    /// Tags of every entry starting in `[from_utc_ms, to_utc_ms)`, keyed by entry id.
    fn load_tags_between(
        conn: &Connection,
        from_utc_ms: i64,
        to_utc_ms: i64,
    ) -> Result<HashMap<i64, Vec<TagId>>, StoreError> {
        let mut stmt = conn.prepare(
            "SELECT entry_id, tag_id FROM entry_tags WHERE entry_id IN
             (SELECT id FROM entries WHERE start_utc >= ?1 AND start_utc < ?2)
             ORDER BY entry_id, tag_id",
        )?;
        let rows = stmt.query_map([from_utc_ms, to_utc_ms], |row| {
            Ok((row.get::<_, i64>(0)?, TagId(row.get(1)?)))
        })?;
        let mut tags: HashMap<i64, Vec<TagId>> = HashMap::new();
        for row in rows {
            let (entry_id, tag_id) = row?;
            tags.entry(entry_id).or_default().push(tag_id);
        }
        Ok(tags)
    }

    /// Maps the `ENTRY_COLUMNS` row; `tag_ids` is filled in separately.
    fn map_row(row: &Row) -> rusqlite::Result<TimeEntry> {
        Ok(TimeEntry {
            id: EntryId(row.get(0)?),
            description: row.get(1)?,
            project_id: row.get::<_, Option<i64>>(2)?.map(ProjectId),
            billable: row.get(3)?,
            tag_ids: Vec::new(),
            start_utc_ms: row.get(4)?,
            end_utc_ms: row.get(5)?,
        })
    }
}
