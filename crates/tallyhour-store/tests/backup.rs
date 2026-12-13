mod support;

use support::{migrated, BackupFixture};
use tallyhour_core::types::Settings;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::reader::BackupReader;
use tallyhour_store::error::StoreError;
use tallyhour_store::types::backup::{
    BackupEntry, BackupMonthOverride, BackupProject, BackupSetting, BackupTag,
};

#[test]
fn snapshots_every_table() {
    let db = migrated();
    BackupFixture::rich(&db);
    let doc = BackupReader::new(&db).snapshot(1_765_620_900_000).unwrap();
    assert_eq!(
        (
            doc.app.as_str(),
            doc.kind.as_str(),
            doc.schema,
            doc.db_version,
            doc.created_at_utc_ms
        ),
        ("tallyhour", "backup", 1, 1, 1_765_620_900_000)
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
                created_at: doc.projects[0].created_at,
            },
            BackupProject {
                id: 2,
                name: "Old".into(),
                color: "#8892A6".into(),
                billable_default: true,
                estimate_minutes: Some(600),
                archived: true,
                created_at: doc.projects[1].created_at,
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
                created_at: doc.entries[0].created_at,
                updated_at: doc.entries[0].updated_at,
                tag_ids: vec![1, 2],
            },
            BackupEntry {
                id: 2,
                description: "Deploy".into(),
                project_id: None,
                billable: true,
                start_utc: BackupFixture::RUNNING_START_MS,
                end_utc: None,
                created_at: doc.entries[1].created_at,
                updated_at: doc.entries[1].updated_at,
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
        refused(br#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":-1}"#),
        damaged
    );
    assert_eq!(
        refused(br#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":1,"entries":"x"}"#),
        damaged
    );
}
