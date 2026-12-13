use std::path::Path;

use rusqlite::Connection;

use crate::clock::Clock;
use crate::constants::{
    BUSY_TIMEOUT_MS, FOREIGN_KEYS_ON, JOURNAL_MODE, MIGRATIONS, PRAGMA_BUSY_TIMEOUT,
    PRAGMA_FOREIGN_KEYS, PRAGMA_JOURNAL_MODE,
};
use crate::error::StoreError;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Database, StoreError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        Self::configured(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Database, StoreError> {
        Self::configured(Connection::open_in_memory()?)
    }

    /// Applies every embedded migration not yet recorded in `schema_version`.
    pub fn migrate(&mut self) -> Result<(), StoreError> {
        let applied = self.applied_version()?;
        for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v > applied) {
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
                (version, Clock::now_ms()),
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    fn configured(conn: Connection) -> Result<Database, StoreError> {
        conn.pragma_update(None, PRAGMA_JOURNAL_MODE, JOURNAL_MODE)?;
        conn.pragma_update(None, PRAGMA_FOREIGN_KEYS, FOREIGN_KEYS_ON)?;
        conn.pragma_update(None, PRAGMA_BUSY_TIMEOUT, BUSY_TIMEOUT_MS)?;
        Ok(Database { conn })
    }

    /// The newest migration this build knows; a backup above it is from a newer app.
    pub fn latest_version() -> i64 {
        MIGRATIONS.last().map_or(0, |(version, _)| *version)
    }

    /// The highest migration recorded in `schema_version` (0 before the first).
    pub fn applied_version(&self) -> Result<i64, StoreError> {
        let table_exists: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_version')",
            [],
            |row| row.get(0),
        )?;
        if !table_exists {
            return Ok(0);
        }
        Ok(self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )?)
    }
}
