#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use rusqlite::params_from_iter;
use tallyhour_core::types::clockify::ClockStyle;
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::import_plan::{CatalogRef, ImportPlan, PlannedEntry};
use tallyhour_core::types::period::YearMonth;
use tallyhour_core::types::Settings;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::repos::tags::TagRepo;

pub fn migrated() -> Database {
    let mut db = Database::open_in_memory().unwrap();
    db.migrate().unwrap();
    db
}

/// Adds project `Platform API` and tag `backend`.
pub fn seeded(db: &Database) -> (ProjectId, TagId) {
    let project = ProjectRepo::new(db)
        .create("Platform API", "#4C8DFF", true, None)
        .unwrap();
    let tag = TagRepo::new(db).create("backend").unwrap();
    (project.id, tag.id)
}

/// The one shared set of rows every backup test starts from.
pub struct BackupFixture;

impl BackupFixture {
    pub const FINISHED_START_MS: i64 = 1_793_610_000_000; // 2026-11-02 09:00 UTC
    pub const FINISHED_END_MS: i64 = 1_793_613_600_000; // 2026-11-02 10:00 UTC
    pub const RUNNING_START_MS: i64 = 1_797_152_400_000; // 2026-12-13 09:00 UTC

    /// `seeded`, an archived project `Old` (estimate 600), tag `team`, a finished
    /// entry tagged backend+team, a running entry, saved default settings and a
    /// month override of 120 hours for 2026-12.
    pub fn rich(db: &Database) {
        let (api, backend) = seeded(db);
        let old = ProjectRepo::new(db)
            .create("Old", "#8892A6", true, Some(600))
            .unwrap();
        ProjectRepo::new(db).set_archived(old.id, true).unwrap();
        let team = TagRepo::new(db).create("team").unwrap();
        let entries = EntryRepo::new(db);
        entries
            .create(&EntryDraft {
                project_id: Some(api),
                tag_ids: vec![team.id, backend],
                ..finished(
                    "Spec review",
                    Self::FINISHED_START_MS,
                    Self::FINISHED_END_MS,
                )
            })
            .unwrap();
        entries
            .start_timer(&draft("Deploy"), Self::RUNNING_START_MS)
            .unwrap();
        SettingsRepo::new(db).save(&Settings::default()).unwrap();
        MonthOverrideRepo::new(db)
            .set(
                YearMonth {
                    year: 2026,
                    month: 12,
                },
                120,
            )
            .unwrap();
    }
}

/// Import plans for the store's import writer; fields the writer ignores are
/// empty or zero.
pub struct PlanFixture;

impl PlanFixture {
    pub fn plan(
        new_projects: &[&str],
        new_tags: &[&str],
        entries: Vec<PlannedEntry>,
    ) -> ImportPlan {
        ImportPlan {
            entries,
            new_projects: new_projects.iter().map(|name| name.to_string()).collect(),
            new_tags: new_tags.iter().map(|name| name.to_string()).collect(),
            duplicates: 0,
            skipped: vec![],
            row_count: 0,
            clock: ClockStyle::H24,
            first_date: None,
            last_date: None,
        }
    }

    /// A billable planned entry.
    pub fn planned(
        description: &str,
        project: Option<CatalogRef<ProjectId>>,
        tags: Vec<CatalogRef<TagId>>,
        start_utc_ms: i64,
        end_utc_ms: i64,
    ) -> PlannedEntry {
        PlannedEntry {
            description: description.to_string(),
            project,
            tags,
            billable: true,
            start_utc_ms,
            end_utc_ms,
        }
    }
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

/// An open draft (no end) with no project or tags.
pub fn draft(description: &str) -> EntryDraft {
    EntryDraft {
        description: description.to_string(),
        project_id: None,
        billable: true,
        tag_ids: vec![],
        start_utc_ms: 0,
        end_utc_ms: None,
    }
}

pub fn finished(description: &str, start_utc_ms: i64, end_utc_ms: i64) -> EntryDraft {
    EntryDraft {
        start_utc_ms,
        end_utc_ms: Some(end_utc_ms),
        ..draft(description)
    }
}

/// A fresh, unique folder under the system temp dir.
pub fn tempdir() -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tallyhour-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
