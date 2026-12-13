mod support;

use support::{finished, migrated, seeded, tempdir, BackupFixture, DamagedBackup};
use tallyhour_core::types::{Settings, YearMonth};
use tallyhour_store::backup::reader::BackupReader;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::backup::safety_copy::SafetyCopy;
use tallyhour_store::database::Database;
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::types::backup::BackupSetting;

#[test]
fn restoring_replaces_everything_with_the_backup() {
    let source = migrated();
    BackupFixture::rich(&source);
    let doc = BackupReader::new(&source).snapshot(1).unwrap();
    let target = migrated();
    seeded(&target);
    EntryRepo::new(&target)
        .create(&finished("gone", 5, 6))
        .unwrap();
    SettingsRepo::new(&target)
        .save(&Settings {
            your_name: "Seeded".into(),
            ..Settings::default()
        })
        .unwrap();
    let january: YearMonth = "2026-01".parse().unwrap();
    MonthOverrideRepo::new(&target).set(january, 80).unwrap();
    Restorer::new(&target).replace_all(&doc).unwrap();
    assert_eq!(
        BackupFixture::without_time(BackupReader::new(&target).snapshot(2).unwrap()),
        BackupFixture::without_time(doc)
    );
    assert_eq!(
        BackupFixture::without_time(BackupReader::new(&target).snapshot(2).unwrap()),
        BackupFixture::without_time(BackupFixture::document())
    );
    assert!(EntryRepo::new(&target).running().unwrap().is_some());
    assert_eq!(
        SettingsRepo::new(&target).load().unwrap(),
        Settings::default()
    );
    let overrides = MonthOverrideRepo::new(&target).list().unwrap();
    assert_eq!(overrides.len(), 1);
    assert_eq!(overrides.get(&january), None);
    let projects = ProjectRepo::new(&target).list(true).unwrap();
    let archived: Vec<(&str, bool)> = projects
        .iter()
        .map(|p| (p.name.as_str(), p.archived))
        .collect();
    assert_eq!(archived, [("Old", true), ("Platform API", false)]);
}

#[test]
fn a_damaged_backup_changes_nothing() {
    let db = migrated();
    BackupFixture::rich(&db);
    let before = BackupFixture::without_time(BackupReader::new(&db).snapshot(0).unwrap());
    for (case, doc) in DamagedBackup::cases(&before) {
        let result = Restorer::new(&db).replace_all(&doc);
        assert!(
            matches!(&result, Err(StoreError::InvalidBackup(m)) if m == "This backup is damaged, so nothing was restored"),
            "{case}: {result:?}"
        );
        assert_eq!(
            BackupFixture::without_time(BackupReader::new(&db).snapshot(0).unwrap()),
            before,
            "{case}"
        );
    }
}

#[test]
fn only_the_app_settings_row_is_restored() {
    let db = migrated();
    let mut doc = BackupFixture::document();
    doc.settings.push(BackupSetting {
        key: "zzz".into(),
        value: "anything".into(),
    });
    Restorer::new(&db).replace_all(&doc).unwrap();
    let settings = BackupReader::new(&db).snapshot(0).unwrap().settings;
    assert_eq!(settings, BackupFixture::document().settings);
}

#[test]
fn a_database_error_that_is_not_the_backup_stays_a_database_error() {
    let unmigrated = Database::open_in_memory().unwrap();
    let result = Restorer::new(&unmigrated).replace_all(&BackupFixture::document());
    assert!(matches!(result, Err(StoreError::Sqlite(_))), "{result:?}");
}

#[test]
fn the_safety_copy_is_a_full_database_and_never_overwrites() {
    let dir = tempdir();
    let mut db = Database::open(&dir.join("tallyhour.db")).unwrap();
    db.migrate().unwrap();
    BackupFixture::rich(&db);
    let copy = dir.join("tallyhour-before-restore-2026-12-13_101500.db");
    SafetyCopy::write(&db, &copy).unwrap();
    let mut opened = Database::open(&copy).unwrap();
    opened.migrate().unwrap();
    assert_eq!(EntryRepo::new(&opened).count().unwrap(), 2);
    assert_eq!(
        BackupFixture::without_time(BackupReader::new(&opened).snapshot(0).unwrap()),
        BackupFixture::without_time(BackupFixture::document())
    );
    drop(opened);
    let copied = std::fs::read(&copy).unwrap();
    let again = SafetyCopy::write(&db, &copy);
    assert!(
        matches!(&again, Err(StoreError::Io(e)) if e.kind() == std::io::ErrorKind::AlreadyExists),
        "{again:?}"
    );
    assert_eq!(std::fs::read(&copy).unwrap(), copied);
}

#[test]
fn an_empty_file_at_the_target_is_not_overwritten_either() {
    let dir = tempdir();
    let db = migrated();
    let copy = dir.join("taken.db");
    std::fs::write(&copy, b"").unwrap();
    let result = SafetyCopy::write(&db, &copy);
    assert!(matches!(result, Err(StoreError::Io(_))), "{result:?}");
    assert_eq!(std::fs::read(&copy).unwrap(), b"");
}

#[test]
fn a_failed_safety_copy_leaves_no_file_behind() {
    let dir = tempdir();
    let db = migrated();
    let copy = dir.join("missing-folder").join("copy.db");
    assert!(SafetyCopy::write(&db, &copy).is_err());
    assert!(!copy.exists());
}

#[test]
fn a_safety_copy_that_cannot_be_filled_removes_the_file_it_claimed() {
    let dir = tempdir();
    let db = migrated();
    let copy = dir.join("copy.db");
    let open_transaction = db.conn().unchecked_transaction().unwrap();
    let result = SafetyCopy::write(&db, &copy);
    drop(open_transaction);
    assert!(matches!(result, Err(StoreError::Sqlite(_))), "{result:?}");
    assert!(!copy.exists());
}
