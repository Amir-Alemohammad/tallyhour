mod support;

use support::{migrated, BackupFixture};
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::reader::BackupReader;
use tallyhour_store::error::StoreError;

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
        (
            doc.projects.len(),
            doc.tags.len(),
            doc.entries.len(),
            doc.settings.len(),
            doc.month_overrides.len()
        ),
        (2, 2, 2, 1, 1)
    );
    assert_eq!(doc.projects[1].estimate_minutes, Some(600));
    assert!(doc.projects[1].archived);
    assert_eq!(doc.entries[0].tag_ids, vec![1, 2]);
    assert_eq!(
        doc.entries.iter().filter(|e| e.end_utc.is_none()).count(),
        1
    );
    assert_eq!(
        BackupJson::parse(&BackupJson::to_bytes(&doc).unwrap()).unwrap(),
        doc
    );
}

#[test]
fn refuses_other_files_newer_backups_and_damaged_ones() {
    let refused = |json: &str| match BackupJson::parse(json.as_bytes()) {
        Err(StoreError::InvalidBackup(m)) => m,
        other => panic!("{other:?}"),
    };
    assert_eq!(refused("not json"), "This file is not a Tallyhour backup");
    assert_eq!(
        refused(r#"{"app":"tallyhour","kind":"export","schema":1,"db_version":1}"#),
        "This file is not a Tallyhour backup"
    );
    assert_eq!(
        refused(r#"{"app":"tallyhour","kind":"backup","schema":2,"db_version":1}"#),
        "This backup was made by a newer Tallyhour. Update the app to restore it."
    );
    assert_eq!(
        refused(r#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":99}"#),
        "This backup was made by a newer Tallyhour. Update the app to restore it."
    );
    assert_eq!(
        refused(r#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":1,"entries":"x"}"#),
        "This backup is damaged, so nothing was restored"
    );
}
