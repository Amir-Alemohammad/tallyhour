#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use rusqlite::params_from_iter;
use rust_decimal::Decimal;
use tallyhour_core::types::clockify::ClockStyle;
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::import_plan::{CatalogRef, ImportPlan, PlannedEntry};
use tallyhour_core::types::Settings;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;
use tallyhour_store::types::backup::BackupDocument;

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

/// The one shared set of rows every backup test starts from, kept as the
/// checked-in backup `tests/fixtures/rich_backup.json`.
pub struct BackupFixture;

impl BackupFixture {
    pub const FINISHED_START_MS: i64 = 1_793_610_000_000; // 2026-11-02 09:00 UTC
    pub const FINISHED_END_MS: i64 = 1_793_613_600_000; // 2026-11-02 10:00 UTC
    pub const RUNNING_START_MS: i64 = 1_797_152_400_000; // 2026-12-13 09:00 UTC
    pub const CREATED_AT_MS: i64 = 1_797_156_900_000; // 2026-12-13 10:15 UTC

    const RICH_JSON: &'static [u8] = include_bytes!("../fixtures/rich_backup.json");

    /// Projects `Platform API` and archived `Old` (estimate 600), tags `backend`
    /// and `team`, a finished entry tagged backend+team, a running entry,
    /// default settings and a month override of 120 hours for 2026-12.
    pub fn document() -> BackupDocument {
        BackupJson::parse(Self::RICH_JSON).unwrap()
    }

    /// Replaces everything in `db` with `document()`.
    pub fn rich(db: &Database) {
        Restorer::new(db).replace_all(&Self::document()).unwrap();
    }

    /// `doc` with its creation time cleared, to compare two snapshots.
    pub fn without_time(mut doc: BackupDocument) -> BackupDocument {
        doc.created_at_utc_ms = 0;
        doc
    }
}

/// Copies of a good backup, each broken in one way a restore must refuse
/// as damaged.
pub struct DamagedBackup;

impl DamagedBackup {
    /// `(what is wrong, the broken copy)` for every refusal rule.
    pub fn cases(good: &BackupDocument) -> Vec<(&'static str, BackupDocument)> {
        let invalid_settings = serde_json::to_string(&Settings {
            amount: Decimal::NEGATIVE_ONE,
            ..Settings::default()
        })
        .unwrap();
        vec![
            ("schema 0", Self::with(good, |d| d.schema = 0)),
            ("db_version 0", Self::with(good, |d| d.db_version = 0)),
            ("db_version -1", Self::with(good, |d| d.db_version = -1)),
            (
                "missing project",
                Self::with(good, |d| d.entries[0].project_id = Some(999)),
            ),
            (
                "missing tag",
                Self::with(good, |d| d.entries[0].tag_ids = vec![999]),
            ),
            (
                "duplicate tag id",
                Self::with(good, |d| d.entries[0].tag_ids = vec![1, 1]),
            ),
            (
                "two running",
                Self::with(good, |d| d.entries[0].end_utc = None),
            ),
            (
                "end before start",
                Self::with(good, |d| d.entries[0].end_utc = Some(0)),
            ),
            (
                "duplicate entry id",
                Self::with(good, |d| d.entries[1].id = 1),
            ),
            (
                "settings not json",
                Self::with(good, |d| d.settings[0].value = "not json".into()),
            ),
            (
                "invalid settings",
                Self::with(good, |d| d.settings[0].value = invalid_settings.clone()),
            ),
            (
                "color not hex",
                Self::with(good, |d| {
                    d.projects[0].color = "red;background:url(x)".into()
                }),
            ),
            (
                "blank project name",
                Self::with(good, |d| d.projects[0].name = "  ".into()),
            ),
            (
                "blank tag name",
                Self::with(good, |d| d.tags[0].name = "".into()),
            ),
            (
                "override too large",
                Self::with(good, |d| d.month_overrides[0].required_hours = 745),
            ),
            (
                "override month unreadable",
                Self::with(good, |d| d.month_overrides[0].year_month = "2026-13".into()),
            ),
        ]
        .into_iter()
        .chain(Self::check_cases(good))
        .collect()
    }

    /// The cases `BackupCheck` alone refuses: names with outer blanks, two names with
    /// the same `NameKey`, and a negative estimate.
    pub fn check_cases(good: &BackupDocument) -> Vec<(&'static str, BackupDocument)> {
        vec![
            (
                "project name with outer blanks",
                Self::with(good, |d| d.projects[0].name = " Work".into()),
            ),
            (
                "tag name with outer blanks",
                Self::with(good, |d| d.tags[0].name = "backend ".into()),
            ),
            (
                "project names differing in case",
                Self::with(good, |d| {
                    d.projects[0].name = "Work".into();
                    d.projects[1].name = "work".into();
                }),
            ),
            (
                "project names differing in Unicode case",
                Self::with(good, |d| {
                    d.projects[0].name = "Ärger".into();
                    d.projects[1].name = "ärger".into();
                }),
            ),
            (
                "tag names differing in case",
                Self::with(good, |d| d.tags[1].name = "Backend".into()),
            ),
            (
                "negative estimate",
                Self::with(good, |d| d.projects[0].estimate_minutes = Some(-1)),
            ),
        ]
    }

    fn with(good: &BackupDocument, change: impl FnOnce(&mut BackupDocument)) -> BackupDocument {
        let mut doc = good.clone();
        change(&mut doc);
        doc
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
