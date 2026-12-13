#![allow(dead_code)]

use rusqlite::params_from_iter;
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_store::database::Database;

pub fn migrated() -> Database {
    let mut db = Database::open_in_memory().unwrap();
    db.migrate().unwrap();
    db
}

/// Inserts a finished entry via raw SQL and returns its id.
pub fn insert_finished_entry(db: &Database, project: Option<ProjectId>, tags: &[TagId]) -> i64 {
    db.conn()
        .execute(
            "INSERT INTO entries (description, project_id, billable, start_utc, end_utc, created_at, updated_at)
             VALUES ('', ?1, 1, 1000, 61000, 0, 0)",
            [project.map(|p| p.0)],
        )
        .unwrap();
    let entry_id = db.conn().last_insert_rowid();
    for tag in tags {
        db.conn()
            .execute(
                "INSERT INTO entry_tags (entry_id, tag_id) VALUES (?1, ?2)",
                [entry_id, tag.0],
            )
            .unwrap();
    }
    entry_id
}

pub fn count(db: &Database, sql: &str, id: i64) -> i64 {
    db.conn()
        .query_row(sql, params_from_iter([id]), |row| row.get(0))
        .unwrap()
}
