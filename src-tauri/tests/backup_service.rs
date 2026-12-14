mod support;

use support::backup_fixture::BackupFixture;
use support::figure_fixture::FigureFixture;
use support::import_fixture::ImportFixture;
use support::zone_fixture::ZoneFixture;
use support::{d, migrated, tempdir};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::app::PendingFiles;
use tallyhour_lib::constants::{RESTORE_MAX_BYTES, SAFETY_COPY_ATTEMPTS};
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{
    BackupService, DataEpoch, RestoreService, RestoreStaging, SafetyCopyName,
};
use tallyhour_lib::types::RestoreDone;
use tallyhour_lib::views::RestoreMapper;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

// BackupService: the JSON backup written where the save dialog pointed.

#[test]
fn backs_up_to_the_picked_path_as_json() {
    let (dir, state) = ImportFixture::state();
    BackupFixture::rich_state(&state);
    assert_eq!(
        BackupService::file_name(d(2026, 12, 13)),
        "tallyhour-backup-2026-12-13.json"
    );
    assert_eq!(BackupService::new(&state).save_if_picked(None, 0), Ok(None));
    let saved = BackupService::new(&state)
        .save_if_picked(Some(dir.path().join("mine")), 0)
        .unwrap()
        .unwrap();
    assert_eq!(saved.file_name, "mine.json");
    let written = std::fs::read(dir.path().join("mine.json")).unwrap();
    assert_eq!(BackupJson::parse(&written).unwrap().entries.len(), 2);
}

// RestoreService: read, preview and confirm a picked backup.

#[test]
fn previews_what_the_backup_holds_and_what_it_replaces() {
    let db = migrated();
    BackupFixture::rich(&db);
    let staged = RestoreService::read(BackupFixture::file("b.json", BackupFixture::RICH)).unwrap();
    let zone = ZoneFixture::utc();
    let p = RestoreService::new(&db, &zone).preview(&staged).unwrap();
    assert_eq!(p.file_name, "b.json");
    assert_eq!(
        FigureFixture::pairs(&p.figures),
        vec![
            ("Backup made", "Dec 13, 2026 10:15"),
            ("Entries", "2"),
            ("Projects", "2"),
            ("Tags", "2"),
            ("Months with different hours", "1"),
            ("Dates", "Nov 2 – Dec 13, 2026"),
            ("Running timer", "Yes"),
        ]
    );
    assert_eq!(
        p.warning,
        "Restoring replaces all data in Tallyhour, including 2 entries now. The current database is copied next to it first."
    );
    assert_eq!(
        RestoreService::read(BackupFixture::file("x.json", b"{}")).unwrap_err(),
        AppError::InvalidInput("This file is not a Tallyhour backup".into())
    );
}

#[test]
fn an_empty_backup_has_no_dates_and_one_entry_is_singular() {
    let zone = ZoneFixture::utc();
    let p = RestoreMapper::preview(&BackupFixture::staged_empty(), 1, &zone);
    assert_eq!(
        FigureFixture::pairs(&p.figures),
        vec![
            ("Backup made", "Dec 13, 2026 10:15"),
            ("Entries", "0"),
            ("Projects", "0"),
            ("Tags", "0"),
            ("Months with different hours", "0"),
            ("Running timer", "No"),
        ]
    );
    assert_eq!(
        p.warning,
        "Restoring replaces all data in Tallyhour, including 1 entry now. The current database is copied next to it first."
    );
    let tehran = FixedOffsetZone::new(210);
    let made = RestoreMapper::preview(&BackupFixture::staged_empty(), 0, &tehran);
    assert_eq!(
        FigureFixture::value(&made.figures, "Backup made"),
        "Dec 13, 2026 13:45"
    );
}

#[test]
fn confirm_writes_the_safety_copy_then_replaces() {
    let dir = tempdir();
    let (db, db_path) = BackupFixture::rich_store(&dir);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let zone = ZoneFixture::utc();
    let done = RestoreService::new(&db, &zone)
        .confirm(&BackupFixture::staged_empty(), &db_path, now)
        .unwrap();
    assert_eq!(
        done,
        RestoreDone {
            safety_copy: "tallyhour-before-restore-2026-12-13_101500.db".into(),
            message: "Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db".into(),
        }
    );
    let copy = Database::open(&dir.path().join(&done.safety_copy)).unwrap();
    assert_eq!(EntryRepo::new(&copy).count().unwrap(), 2);
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 0);
}

#[test]
fn a_taken_safety_copy_name_gets_a_number() {
    let dir = tempdir();
    let (db, db_path) = BackupFixture::rich_store(&dir);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    assert_eq!(
        (
            SafetyCopyName::beside(&db_path, now, 1),
            SafetyCopyName::beside(&db_path, now, 2)
        ),
        (
            dir.path()
                .join("tallyhour-before-restore-2026-12-13_101500.db"),
            dir.path()
                .join("tallyhour-before-restore-2026-12-13_101500-2.db")
        )
    );
    std::fs::write(SafetyCopyName::beside(&db_path, now, 1), b"taken").unwrap();
    let zone = ZoneFixture::utc();
    let done = RestoreService::new(&db, &zone)
        .confirm(&BackupFixture::staged_empty(), &db_path, now)
        .unwrap();
    assert_eq!(
        done.safety_copy,
        "tallyhour-before-restore-2026-12-13_101500-2.db"
    );
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 0);
}

#[test]
fn no_safety_copy_means_no_restore() {
    let dir = tempdir();
    let (db, db_path) = BackupFixture::rich_store(&dir);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    for attempt in 1..=SAFETY_COPY_ATTEMPTS {
        std::fs::write(SafetyCopyName::beside(&db_path, now, attempt), b"taken").unwrap();
    }
    let zone = ZoneFixture::utc();
    assert_eq!(
        RestoreService::new(&db, &zone).confirm(&BackupFixture::staged_empty(), &db_path, now),
        Err(AppError::InvalidInput(
            "The current data could not be copied first, so nothing was restored".into()
        ))
    );
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 2);
    let first = SafetyCopyName::beside(&db_path, now, 1);
    assert_eq!(std::fs::read(first).unwrap(), b"taken");
}

#[test]
fn a_damaged_backup_replaces_nothing_and_the_safety_copy_stays() {
    let dir = tempdir();
    let (db, db_path) = BackupFixture::rich_store(&dir);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let zone = ZoneFixture::utc();
    assert_eq!(
        RestoreService::new(&db, &zone).confirm(&BackupFixture::staged_damaged(), &db_path, now),
        Err(AppError::InvalidInput(
            "This backup is damaged, so nothing was restored".into()
        ))
    );
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 2);
    assert!(SafetyCopyName::beside(&db_path, now, 1).exists());
}

// RestoreStaging: what the restore commands run once the dialog has given a path.

#[test]
fn stages_a_picked_backup_and_previews_it() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let epoch = DataEpoch::default();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &zone);
    let preview = staging
        .stage(&BackupFixture::on_disk(&dir, BackupFixture::RICH))
        .unwrap();
    assert_eq!(
        (
            preview.file_name.as_str(),
            FigureFixture::value(&preview.figures, "Entries")
        ),
        ("backup.json", "2")
    );
    assert_eq!(
        pending.restore.with(|staged| Ok(staged.doc.entries.len())),
        Ok(2)
    );
}

#[test]
fn a_refused_backup_clears_the_earlier_pick() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let epoch = DataEpoch::default();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &zone);
    let again = Err(AppError::InvalidInput("Pick the file again".into()));
    staging
        .stage(&BackupFixture::on_disk(&dir, BackupFixture::RICH))
        .unwrap();
    assert_eq!(
        staging.stage(&BackupFixture::on_disk(&dir, b"{}")),
        Err(AppError::InvalidInput(
            "This file is not a Tallyhour backup".into()
        ))
    );
    assert_eq!(pending.restore.with(|_| Ok(())), again);
    staging
        .stage(&BackupFixture::on_disk(&dir, BackupFixture::RICH))
        .unwrap();
    let huge = tempdir();
    let path = huge.path().join("huge.json");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(RESTORE_MAX_BYTES + 1)
        .unwrap();
    assert_eq!(
        staging.stage(&path),
        Err(AppError::InvalidInput(
            "That file is too large (over 100 MB)".into()
        ))
    );
    assert_eq!(pending.restore.with(|_| Ok(())), again);
}

#[test]
fn a_damaged_backup_is_refused_at_pick_time_and_no_file_is_created() {
    let (dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let epoch = DataEpoch::default();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &zone);
    let picked = BackupFixture::on_disk(&dir, &BackupFixture::damaged_bytes());
    let before = BackupFixture::files_beside(state.db_path());
    assert_eq!(
        staging.stage(&picked),
        Err(AppError::InvalidInput(
            "This backup is damaged, so nothing was restored".into()
        ))
    );
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    assert_eq!(
        staging.confirm(now),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
    assert_eq!(BackupFixture::files_beside(state.db_path()), before);
}

#[test]
fn confirm_uses_the_staged_backup_up_even_when_it_fails() {
    let (_dir, state) = ImportFixture::state();
    let pending = PendingFiles::default();
    let zone = ZoneFixture::utc();
    let epoch = DataEpoch::default();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &zone);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let again = Err(AppError::InvalidInput("Pick the file again".into()));
    pending.restore.put(BackupFixture::staged_damaged());
    assert!(staging.confirm(now).is_err());
    assert_eq!(staging.confirm(now), again);
    assert_eq!(epoch.current(), 0);
    pending.restore.put(BackupFixture::staged_empty());
    let later = now + chrono::Duration::seconds(1);
    assert_eq!(
        staging.confirm(later).unwrap().safety_copy,
        "tallyhour-before-restore-2026-12-13_101501.db"
    );
    assert_eq!(epoch.current(), 1);
    assert_eq!(staging.confirm(later), again);
}

// The work time zone travels with a backup.

#[test]
fn restore_brings_back_time_zone() {
    let (dir, state) = ImportFixture::state();
    BackupFixture::save_zone(&state, Some("Asia/Tehran"));
    BackupService::new(&state)
        .save_if_picked(Some(dir.path().join("zoned")), 0)
        .unwrap();
    BackupFixture::save_zone(&state, None);
    let live = ZoneFixture::live(None);
    let pending = PendingFiles::default();
    let epoch = DataEpoch::default();
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &live);
    staging.stage(&dir.path().join("zoned.json")).unwrap();
    staging.confirm(now).unwrap();
    assert_eq!(
        (BackupFixture::saved_zone(&state), live.name()),
        (Some("Asia/Tehran".to_string()), "Asia/Tehran".to_string())
    );
}

#[test]
fn restore_unknown_zone_becomes_system_not_refused() {
    let (dir, state) = ImportFixture::state();
    let live = ZoneFixture::live(Some("Asia/Tehran"));
    let pending = PendingFiles::default();
    let epoch = DataEpoch::default();
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let bytes = BackupJson::to_bytes(&BackupFixture::staged_with_zone("Mars/Olympus").doc).unwrap();
    let staging = RestoreStaging::new(&pending, &state, &epoch, &live);
    staging
        .stage(&BackupFixture::on_disk(&dir, &bytes))
        .unwrap();
    staging.confirm(now).unwrap();
    assert_eq!(
        (BackupFixture::saved_zone(&state), live.is_system()),
        (Some("Mars/Olympus".to_string()), true)
    );
}
