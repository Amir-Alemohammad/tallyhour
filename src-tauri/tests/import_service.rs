mod support;

use chrono::NaiveDate;
use support::figure_fixture::FigureFixture;
use support::import_fixture::ImportFixture;
use support::tempdir;
use support::zone_fixture::ZoneFixture;
use tallyhour_core::types::clockify::{DateOrder, SkipReason, SkippedRow};
use tallyhour_core::types::import_plan::{ImportPlan, PlannedEntry};
use tallyhour_lib::app::PendingFiles;
use tallyhour_lib::constants::IMPORT_MAX_BYTES;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{ImportReader, ImportService, ImportStaging};
use tallyhour_lib::types::{ImportDone, ImportPreview};
use tallyhour_lib::views::ImportMapper;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::types::import_counts::ImportCounts;

// Planning a staged file against the database, then writing it.

#[test]
fn previews_a_detected_file() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let p = ImportStaging::new(&pending, &state, &zone)
        .preview_staged(&ImportFixture::staged(ImportFixture::US), None)
        .unwrap();
    assert_eq!(p.date_order, Some(DateOrder::MonthFirst));
    assert_eq!(
        FigureFixture::pairs(&p.figures),
        vec![
            ("Format", "MM/DD/YYYY · 12-hour"),
            ("Rows in the file", "3"),
            ("Dates", "Nov 3 – Nov 13, 2026"),
            ("New entries", "2"),
            ("Already in Tallyhour", "0"),
            ("Skipped", "1"),
            ("New projects", "1"),
            ("New tags", "2"),
        ]
    );
    assert_eq!(
        (p.new_projects.clone(), p.new_tags.clone()),
        (
            vec!["Platform API".to_string()],
            vec!["backend".to_string(), "api".to_string()]
        )
    );
    assert_eq!(
        (p.skipped_lines.clone(), p.skipped_more),
        (
            vec!["Line 5: the end is not after the start".to_string()],
            0
        )
    );
    assert_eq!(
        (p.file_name.as_str(), p.import_label.as_str(), p.can_import),
        ("report.csv", "Import 2 entries", true)
    );
}

#[test]
fn an_ambiguous_file_asks_before_anything_else() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let service = ImportStaging::new(&pending, &state, &zone);
    let ambiguous = ImportFixture::staged(ImportFixture::AMBIGUOUS);
    let asked = service.preview_staged(&ambiguous, None).unwrap();
    assert_eq!(
        (
            asked.date_order,
            asked.order_sample.as_deref(),
            asked.figures.len(),
            asked.can_import,
            asked.import_label.as_str()
        ),
        (None, Some("03/04/2026"), 0, false, "Import")
    );
    assert_eq!(
        service.commit_staged(&ambiguous, None),
        Err(AppError::InvalidInput("Pick the date order first".into()))
    );
    assert_eq!(
        state.with_db(|db| Ok(ProjectRepo::new(db).list(true)?.len())),
        Ok(0)
    );
    let picked = service
        .preview_staged(&ambiguous, Some(DateOrder::DayFirst))
        .unwrap();
    assert_eq!(
        (picked.date_order, FigureFixture::pairs(&picked.figures)[0]),
        (
            Some(DateOrder::DayFirst),
            ("Format", "DD/MM/YYYY · 24-hour")
        )
    );
}

#[test]
fn a_detected_order_wins_over_the_one_asked_for() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let p = ImportStaging::new(&pending, &state, &zone)
        .preview_staged(
            &ImportFixture::staged(ImportFixture::US),
            Some(DateOrder::DayFirst),
        )
        .unwrap();
    assert_eq!(p.date_order, Some(DateOrder::MonthFirst));
}

#[test]
fn commits_once_and_a_second_import_finds_nothing_new() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let service = ImportStaging::new(&pending, &state, &zone);
    let us = ImportFixture::staged(ImportFixture::US);
    assert_eq!(
        service.commit_staged(&us, None).unwrap(),
        ImportDone {
            entries: 2,
            message: "Imported 2 entries from Clockify · 1 new project · 2 new tags".into()
        }
    );
    assert_eq!(
        state.with_db(|db| Ok(ProjectRepo::new(db).list(true)?[0].color.clone())),
        Ok("#4C8DFF".to_string())
    );
    let again = service.preview_staged(&us, None).unwrap();
    assert_eq!(
        (
            FigureFixture::value(&again.figures, "New entries"),
            FigureFixture::value(&again.figures, "Already in Tallyhour")
        ),
        ("0", "2")
    );
    assert!(again.figures.iter().all(|f| f.label != "Dates"));
    assert_eq!(
        (again.import_label.as_str(), again.can_import),
        ("Nothing new to import", false)
    );
    assert_eq!(
        service.commit_staged(&us, None),
        Err(AppError::InvalidInput("Nothing new to import".into()))
    );
}

#[test]
fn refuses_bad_files_and_caps_the_skip_list() {
    assert_eq!(
        ImportReader::read(ImportFixture::file(ImportFixture::MIXED)),
        Err(AppError::InvalidInput(
            "The dates in this file use more than one order".into()
        ))
    );
    assert_eq!(
        ImportReader::read(ImportFixture::file(b"")),
        Err(AppError::InvalidInput("That file has no rows".into()))
    );
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let p = ImportStaging::new(&pending, &state, &zone)
        .preview_staged(
            &ImportFixture::staged(ImportFixture::BAD_TIME_25_ROWS),
            None,
        )
        .unwrap();
    assert_eq!(
        (
            p.skipped_lines.len(),
            p.skipped_more,
            p.skipped_lines[0].as_str()
        ),
        (20, 5, "Line 2: unreadable time")
    );
}

// ImportStaging: what the commands run once the dialog has given a path.

#[test]
fn stages_a_picked_file_and_previews_it() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let staging = ImportStaging::new(&pending, &state, &zone);
    let preview = staging
        .stage(&ImportFixture::on_disk(&dir, ImportFixture::US))
        .unwrap();
    assert_eq!(
        (preview.file_name.as_str(), preview.can_import),
        ("report.csv", true)
    );
    assert_eq!(
        pending.import.with(|staged| Ok(staged.file_name.clone())),
        Ok("report.csv".to_string())
    );
}

#[test]
fn a_file_over_the_cap_is_refused_and_clears_the_earlier_pick() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let staging = ImportStaging::new(&pending, &state, &zone);
    staging
        .stage(&ImportFixture::on_disk(&dir, ImportFixture::US))
        .unwrap();
    let huge = tempdir();
    let path = huge.path().join("huge.csv");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(IMPORT_MAX_BYTES + 1)
        .unwrap();
    assert_eq!(
        staging.stage(&path),
        Err(AppError::InvalidInput(
            "That file is too large (over 50 MB)".into()
        ))
    );
    assert_eq!(
        staging.preview(DateOrder::DayFirst),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
}

#[test]
fn a_file_that_cannot_be_previewed_is_not_kept() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let staging = ImportStaging::new(&pending, &state, &zone);
    staging
        .stage(&ImportFixture::on_disk(&dir, ImportFixture::US))
        .unwrap();
    assert_eq!(
        staging.stage(&ImportFixture::on_disk(&dir, ImportFixture::MIXED)),
        Err(AppError::InvalidInput(
            "The dates in this file use more than one order".into()
        ))
    );
    assert_eq!(
        staging.commit(None),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
}

#[test]
fn a_preview_that_fails_after_a_good_parse_clears_staging() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let staging = ImportStaging::new(&pending, &state, &zone);
    staging
        .stage(&ImportFixture::on_disk(&dir, ImportFixture::US))
        .unwrap();
    ImportFixture::break_entries_table(&state);
    assert!(matches!(
        staging.stage(&ImportFixture::on_disk(&dir, ImportFixture::US)),
        Err(AppError::Database(_))
    ));
    assert_eq!(
        pending.import.with(|staged| Ok(staged.file_name.clone())),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
}

#[test]
fn import_service_reads_rows_outside_and_writes_inside_the_lock() {
    let (_dir, state) = ImportFixture::state();
    let zone = ZoneFixture::utc();
    let service = ImportService::new(&zone);
    let us = ImportFixture::staged(ImportFixture::US);
    let order = ImportService::order(&us, None).unwrap();
    let counts = state
        .with_db(|db| ImportService::write(db, service.rows(&us, order)))
        .unwrap();
    assert_eq!((counts.entries, counts.projects, counts.tags), (2, 1, 2));
    assert_eq!(
        state.with_db(|db| ImportService::write(db, service.rows(&us, order))),
        Err(AppError::InvalidInput("Nothing new to import".into()))
    );
}

#[test]
fn a_failed_commit_keeps_the_file_and_a_good_one_uses_it_up() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let staging = ImportStaging::new(&pending, &state, &zone);
    staging
        .stage(&ImportFixture::on_disk(&dir, ImportFixture::AMBIGUOUS))
        .unwrap();
    assert_eq!(
        staging.commit(None),
        Err(AppError::InvalidInput("Pick the date order first".into()))
    );
    assert_eq!(
        staging.commit(Some(DateOrder::DayFirst)).unwrap().entries,
        2
    );
    assert_eq!(
        staging.preview(DateOrder::DayFirst),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
}

#[test]
fn a_failed_commit_never_overwrites_a_newer_pick() {
    let pending = PendingFiles::default();
    pending
        .import
        .put(ImportFixture::staged(ImportFixture::AMBIGUOUS));
    let taken = pending.import.take().unwrap();
    pending.import.put(ImportFixture::staged(ImportFixture::US));
    pending.import.put_back(taken);
    assert_eq!(
        pending.import.with(|staged| Ok(staged.table.records.len())),
        Ok(3)
    );
}

// ImportMapper: the copy of the dialog and the toast.

#[test]
fn every_skip_reason_has_its_own_text() {
    let reasons = [
        SkipReason::BadDate,
        SkipReason::BadTime,
        SkipReason::NoEnd,
        SkipReason::EndNotAfterStart,
        SkipReason::SkippedLocalTime,
        SkipReason::AmbiguousLocalTime,
        SkipReason::BadBillable,
    ];
    let plan = ImportPlan {
        skipped: reasons
            .iter()
            .enumerate()
            .map(|(i, &reason)| SkippedRow {
                line: i as u64 + 2,
                reason,
            })
            .collect(),
        ..ImportFixture::empty_plan()
    };
    assert_eq!(
        ImportMapper::preview("a.csv", DateOrder::YearFirst, &plan, "").skipped_lines,
        vec![
            "Line 2: unreadable date",
            "Line 3: unreadable time",
            "Line 4: no end time",
            "Line 5: the end is not after the start",
            "Line 6: that time does not exist on this date",
            "Line 7: the time falls in the hour repeated when clocks went back",
            "Line 8: billable must be Yes or No",
        ]
    );
}

#[test]
fn counts_are_grouped_and_nouns_follow_the_count() {
    let entry = PlannedEntry {
        description: String::new(),
        project: None,
        tags: vec![],
        billable: true,
        start_utc_ms: 0,
        end_utc_ms: 1,
    };
    let plan = ImportPlan {
        entries: vec![entry; 1204],
        first_date: NaiveDate::from_ymd_opt(2025, 12, 30),
        last_date: NaiveDate::from_ymd_opt(2026, 1, 2),
        ..ImportFixture::empty_plan()
    };
    let preview: ImportPreview = ImportMapper::preview("a.csv", DateOrder::YearFirst, &plan, "");
    assert_eq!(
        (
            FigureFixture::value(&preview.figures, "Format"),
            FigureFixture::value(&preview.figures, "New entries"),
            FigureFixture::value(&preview.figures, "Dates"),
            preview.import_label.as_str()
        ),
        (
            "YYYY-MM-DD · 24-hour",
            "1,204",
            "Dec 30, 2025 – Jan 2, 2026",
            "Import 1,204 entries"
        )
    );
    let one = ImportPlan {
        entries: plan.entries[..1].to_vec(),
        ..plan
    };
    assert_eq!(
        ImportMapper::preview("a.csv", DateOrder::YearFirst, &one, "").import_label,
        "Import 1 entry"
    );
    let done = |entries, projects, tags| {
        ImportMapper::done(&ImportCounts {
            entries,
            projects,
            tags,
        })
        .message
    };
    assert_eq!(
        done(1204, 3, 5),
        "Imported 1,204 entries from Clockify · 3 new projects · 5 new tags"
    );
    assert_eq!(
        done(1, 1, 0),
        "Imported 1 entry from Clockify · 1 new project"
    );
    assert_eq!(
        done(2, 0, 1),
        "Imported 2 entries from Clockify · 1 new tag"
    );
}

#[test]
fn preview_names_zone() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::live(Some("Asia/Tehran"));
    let staging = ImportStaging::new(&pending, &state, &zone);
    let preview = staging
        .preview_staged(&ImportFixture::staged(ImportFixture::US), None)
        .unwrap();
    assert!(preview.zone_label.starts_with("Asia/Tehran (UTC+0"));
    let asked = staging
        .preview_staged(&ImportFixture::staged(ImportFixture::AMBIGUOUS), None)
        .unwrap();
    assert_eq!(asked.zone_label, preview.zone_label);
}
