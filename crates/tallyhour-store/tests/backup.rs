mod support;

use support::{migrated, BackupFixture, DamagedBackup};
use tallyhour_core::types::Settings;
use tallyhour_store::backup::check::BackupCheck;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::reader::BackupReader;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::constants::BACKUP_DAMAGED;
use tallyhour_store::error::StoreError;
use tallyhour_store::types::backup::{
    BackupEntry, BackupMonthOverride, BackupProject, BackupSetting, BackupTag,
};

#[test]
fn snapshots_every_table() {
    let db = migrated();
    BackupFixture::rich(&db);
    let doc = BackupReader::new(&db)
        .snapshot(BackupFixture::CREATED_AT_MS)
        .unwrap();
    assert_eq!(
        (
            doc.app.as_str(),
            doc.kind.as_str(),
            doc.schema,
            doc.db_version,
            doc.created_at_utc_ms
        ),
        ("tallyhour", "backup", 1, 1, BackupFixture::CREATED_AT_MS)
    );
    assert_eq!(
        doc.projects,
        vec![
            BackupProject {
                id: 1,
                name: "Platform API".into(),
                color: "#4C8DFF".into(),
                billable_default: true,
                estimate_minutes: None,
                archived: false,
                created_at: 1_793_520_000_000,
            },
            BackupProject {
                id: 2,
                name: "Old".into(),
                color: "#8892A6".into(),
                billable_default: true,
                estimate_minutes: Some(600),
                archived: true,
                created_at: 1_793_523_600_000,
            },
        ]
    );
    assert_eq!(
        doc.tags,
        vec![
            BackupTag {
                id: 1,
                name: "backend".into()
            },
            BackupTag {
                id: 2,
                name: "team".into()
            },
        ]
    );
    assert_eq!(
        doc.entries,
        vec![
            BackupEntry {
                id: 1,
                description: "Spec review".into(),
                project_id: Some(1),
                billable: true,
                start_utc: BackupFixture::FINISHED_START_MS,
                end_utc: Some(BackupFixture::FINISHED_END_MS),
                created_at: BackupFixture::FINISHED_END_MS,
                updated_at: BackupFixture::FINISHED_END_MS,
                tag_ids: vec![1, 2],
            },
            BackupEntry {
                id: 2,
                description: "Deploy".into(),
                project_id: None,
                billable: true,
                start_utc: BackupFixture::RUNNING_START_MS,
                end_utc: None,
                created_at: BackupFixture::RUNNING_START_MS,
                updated_at: BackupFixture::RUNNING_START_MS,
                tag_ids: vec![],
            },
        ]
    );
    assert_eq!(
        doc.settings,
        vec![BackupSetting {
            key: "app".into(),
            value: serde_json::to_string(&Settings::default()).unwrap(),
        }]
    );
    assert_eq!(
        doc.month_overrides,
        vec![BackupMonthOverride {
            year_month: "2026-12".into(),
            required_hours: 120,
        }]
    );
    assert_eq!(doc, BackupFixture::document());
    assert_eq!(
        BackupJson::parse(&BackupJson::to_bytes(&doc).unwrap()).unwrap(),
        doc
    );
}

#[test]
fn refuses_other_files_newer_backups_and_damaged_ones() {
    let refused = |bytes: &[u8]| match BackupJson::parse(bytes) {
        Err(StoreError::InvalidBackup(m)) => m,
        other => panic!("{other:?}"),
    };
    let not_a_backup = "This file is not a Tallyhour backup";
    let newer = "This backup was made by a newer Tallyhour. Update the app to restore it.";
    let damaged = "This backup is damaged, so nothing was restored";
    assert_eq!(refused(b"not json"), not_a_backup);
    assert_eq!(refused(b""), not_a_backup);
    assert_eq!(refused(&[0xFF, 0xFE, 0x7B, 0x7D]), not_a_backup);
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"export","schema":1,"db_version":1}"#),
        not_a_backup
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":99999999999,"db_version":1}"#),
        not_a_backup
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","db_version":1}"#),
        not_a_backup
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":2,"db_version":1}"#),
        newer
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":99}"#),
        newer
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":1}"#),
        damaged
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":1,"entries":"x"}"#),
        damaged
    );
}

#[test]
fn a_full_backup_with_a_negative_db_version_parses_and_is_refused_by_the_restore() {
    let mut doc = BackupFixture::document();
    doc.db_version = -1;
    let parsed = BackupJson::parse(&BackupJson::to_bytes(&doc).unwrap()).unwrap();
    assert_eq!(parsed.db_version, -1);
    let result = Restorer::new(&migrated()).replace_all(&parsed);
    assert!(
        matches!(&result, Err(StoreError::InvalidBackup(m)) if m == BACKUP_DAMAGED),
        "{result:?}"
    );
}

#[test]
fn the_check_passes_the_valid_fixture() {
    let result = BackupCheck::new(&BackupFixture::document()).run();
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn the_check_refuses_outer_blanks_and_negative_estimates() {
    for (case, doc) in DamagedBackup::check_cases(&BackupFixture::document()) {
        let result = BackupCheck::new(&doc).run();
        assert!(
            matches!(&result, Err(StoreError::InvalidBackup(m)) if m == BACKUP_DAMAGED),
            "{case}: {result:?}"
        );
    }
}

#[test]
fn unicode_case_twins_pass_the_check_and_restore() {
    let mut doc = BackupFixture::document();
    doc.projects[0].name = "Ärger".into();
    doc.projects[1].name = "ärger".into();
    assert!(BackupCheck::new(&doc).run().is_ok());
    let db = migrated();
    Restorer::new(&db).replace_all(&doc).unwrap();
    let restored = BackupReader::new(&db).snapshot(0).unwrap();
    let mut names: Vec<String> = restored.projects.into_iter().map(|p| p.name).collect();
    names.sort();
    assert_eq!(names, ["Ärger", "ärger"]);
}
