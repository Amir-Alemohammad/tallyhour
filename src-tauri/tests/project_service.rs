mod support;

use support::{d, input, migrated, utc};
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::ProjectService;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;

fn add_running(db: &Database, project: i64, start_ms: i64) {
    let draft = EntryDraft {
        description: "running".to_string(),
        project_id: Some(ProjectId(project)),
        billable: true,
        tag_ids: Vec::new(),
        start_utc_ms: start_ms,
        end_utc_ms: None,
    };
    EntryRepo::new(db).start_timer(&draft, start_ms).unwrap();
}

fn add_entry(db: &Database, project: i64, start_ms: i64, minutes: i64) {
    EntryRepo::new(db)
        .create(&EntryDraft {
            description: "work".to_string(),
            project_id: Some(ProjectId(project)),
            billable: true,
            tag_ids: Vec::new(),
            start_utc_ms: start_ms,
            end_utc_ms: Some(start_ms + minutes * 60_000),
        })
        .unwrap();
}

#[test]
fn page_counts_this_month_by_local_date_and_shows_estimate_progress() {
    let db = migrated();
    let zone = FixedOffsetZone::new(210);
    let svc = ProjectService::new(&db, &zone);
    let project = svc.add(&input("Platform API", "#4C8DFF", "400")).unwrap();
    add_entry(&db, project.id, utc(2026, 10, 31, 21, 0), 60);
    add_entry(&db, project.id, utc(2026, 11, 30, 21, 0), 60);
    add_entry(&db, project.id, utc(2026, 10, 10, 8, 0), 8925);
    let row = &svc.page(false, d(2026, 11, 15)).unwrap().rows[0];
    assert_eq!((row.month_minutes, row.month_label.as_str()), (60, "1:00"));
    assert_eq!(row.estimate_hours, Some(400));
    assert_eq!(row.estimate_percent, Some(37));
    assert_eq!(
        row.estimate_label.as_deref(),
        Some("151 of 400 h, all time")
    );
}

#[test]
fn add_trims_and_validates_input() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let today = d(2026, 11, 15);
    assert_eq!(
        svc.add(&input("  Ops ", "#2BB3A3", "0")).unwrap().name,
        "Ops"
    );
    assert!(
        matches!(svc.add(&input("X", "red", "0")), Err(AppError::InvalidInput(m)) if m == "Pick a color")
    );
    assert!(
        matches!(svc.add(&input("Y", "#2BB3A3", "1.5")), Err(AppError::InvalidInput(m)) if m == "Enter the estimate as whole hours, 0 for none")
    );
    assert!(
        matches!(svc.add(&input(" ", "#2BB3A3", "0")), Err(AppError::InvalidInput(m)) if m == "Give the project a name")
    );
    assert!(matches!(
        svc.add(&input("ops", "#2BB3A3", "0")),
        Err(AppError::DuplicateName(_))
    ));
    assert_eq!(svc.page(true, today).unwrap().rows[0].estimate_hours, None);
}

#[test]
fn edit_renames_and_keeps_archived() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let id = svc.add(&input("Ops", "#2BB3A3", "0")).unwrap().id;
    svc.set_archived(id, true).unwrap();
    let view = svc.edit(id, &input("Ops 2", "#2BB3A3", "12")).unwrap();
    assert!(view.archived);
    let rows = svc.page(true, d(2026, 11, 15)).unwrap().rows;
    assert_eq!(
        (rows[0].name.as_str(), rows[0].estimate_hours),
        ("Ops 2", Some(12))
    );
}

#[test]
fn archived_rows_only_with_the_switch_and_restore_works() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let today = d(2026, 11, 15);
    let id = svc.add(&input("Ops", "#2BB3A3", "0")).unwrap().id;
    assert!(svc.set_archived(id, true).unwrap().archived);
    assert!(svc.page(false, today).unwrap().rows.is_empty());
    assert!(svc.page(true, today).unwrap().rows[0].archived);
    assert!(!svc.set_archived(id, false).unwrap().archived);
}

#[test]
fn delete_is_refused_while_entries_exist() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let with_entries = svc.add(&input("Busy", "#2BB3A3", "0")).unwrap().id;
    let empty = svc.add(&input("Empty", "#2BB3A3", "0")).unwrap().id;
    add_entry(&db, with_entries, utc(2026, 11, 1, 8, 0), 30);
    assert_eq!(
        svc.delete(with_entries).unwrap_err(),
        AppError::ProjectHasEntries
    );
    svc.delete(empty).unwrap();
    assert_eq!(svc.delete(empty).unwrap_err(), AppError::NotFound);
}

#[test]
fn page_offers_the_palette_and_the_next_color() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let page = ProjectService::new(&db, &zone)
        .page(true, d(2026, 11, 15))
        .unwrap();
    assert_eq!(page.palette.len(), 8);
    assert_eq!(page.next_color, "#4C8DFF");
}

#[test]
fn estimate_text_is_trimmed_capped_and_never_negative() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let refused = |text: &str| matches!(svc.add(&input("Z", "#2BB3A3", text)), Err(AppError::InvalidInput(m)) if m == "Enter the estimate as whole hours, 0 for none");
    assert!(refused("-1"));
    assert!(refused("100001"));
    assert!(refused(""));
    svc.add(&input("Padded", "#2BB3A3", " 12 ")).unwrap();
    svc.add(&input("Max", "#2BB3A3", "100000")).unwrap();
    let rows = svc.page(true, d(2026, 11, 15)).unwrap().rows;
    let hours = |name: &str| rows.iter().find(|r| r.name == name).unwrap().estimate_hours;
    assert_eq!(hours("Padded"), Some(12));
    assert_eq!(hours("Max"), Some(100_000));
}

#[test]
fn project_without_estimate_has_no_progress_fields() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let id = svc.add(&input("Free", "#2BB3A3", "0")).unwrap().id;
    add_entry(&db, id, utc(2026, 11, 2, 8, 0), 90);
    let row = &svc.page(false, d(2026, 11, 15)).unwrap().rows[0];
    assert_eq!(
        (row.estimate_percent, row.estimate_label.clone()),
        (None, None)
    );
    assert_eq!(row.month_minutes, 90);
}

#[test]
fn progress_is_capped_at_100_percent_when_over_the_estimate() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let id = svc.add(&input("Over", "#2BB3A3", "1")).unwrap().id;
    add_entry(&db, id, utc(2026, 11, 2, 8, 0), 150);
    let row = &svc.page(false, d(2026, 11, 15)).unwrap().rows[0];
    assert_eq!(row.estimate_percent, Some(100));
    assert_eq!(row.estimate_label.as_deref(), Some("3 of 1 h, all time"));
}

#[test]
fn month_hours_skip_running_entries_and_keep_projects_apart() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let a = svc.add(&input("A", "#2BB3A3", "0")).unwrap().id;
    let b = svc.add(&input("B", "#2BB3A3", "0")).unwrap().id;
    add_entry(&db, a, utc(2026, 11, 2, 8, 0), 30);
    add_entry(&db, b, utc(2026, 11, 3, 8, 0), 45);
    add_running(&db, a, utc(2026, 11, 4, 8, 0));
    let rows = svc.page(false, d(2026, 11, 15)).unwrap().rows;
    assert_eq!((rows[0].name.as_str(), rows[0].month_minutes), ("A", 30));
    assert_eq!((rows[1].name.as_str(), rows[1].month_minutes), ("B", 45));
}

#[test]
fn names_differing_only_in_unicode_case_are_duplicates() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = ProjectService::new(&db, &zone);
    let first = svc.add(&input("Ärger", "#2BB3A3", "0")).unwrap().id;
    let other = svc.add(&input("Ops", "#2BB3A3", "0")).unwrap().id;
    assert!(matches!(
        svc.add(&input("ärger", "#2BB3A3", "0")),
        Err(AppError::DuplicateName(_))
    ));
    assert!(matches!(
        svc.edit(other, &input("ÄRGER", "#2BB3A3", "0")),
        Err(AppError::DuplicateName(_))
    ));
    let renamed = svc.edit(first, &input("ärger", "#2BB3A3", "0")).unwrap();
    assert_eq!(renamed.name, "ärger");
}

#[test]
fn an_existing_unicode_twin_can_still_be_edited_without_a_rename() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let repo = ProjectRepo::new(&db);
    let upper = repo.create("Ärger", "#2BB3A3", true, None).unwrap().id.0;
    let lower = repo.create("ärger", "#2BB3A3", true, None).unwrap().id.0;
    let ops = repo.create("Ops", "#2BB3A3", true, None).unwrap().id.0;
    let svc = ProjectService::new(&db, &zone);
    let edited = svc.edit(upper, &input("Ärger", "#4C8DFF", "12")).unwrap();
    assert_eq!(
        (edited.name.as_str(), edited.color.as_str()),
        ("Ärger", "#4C8DFF")
    );
    assert!(svc.edit(lower, &input(" ärger ", "#4C8DFF", "0")).is_ok());
    assert!(matches!(
        svc.edit(upper, &input("OPS", "#2BB3A3", "0")),
        Err(AppError::DuplicateName(_))
    ));
    assert!(svc.edit(ops, &input("Ops", "#2BB3A3", "3")).is_ok());
}
