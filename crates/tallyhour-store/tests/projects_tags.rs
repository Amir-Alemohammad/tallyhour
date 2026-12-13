mod support;

use support::{count, insert_finished_entry, migrated};
use tallyhour_store::database::Database;
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

#[test]
fn migrates_and_creates_projects_with_unique_names() {
    let mut db = Database::open_in_memory().unwrap();
    db.migrate().unwrap();
    let repo = ProjectRepo::new(&db);
    repo.create("Platform API", "#4C8DFF", true, Some(24000))
        .unwrap();
    assert!(matches!(
        repo.create("platform api", "#000000", true, None),
        Err(StoreError::DuplicateName(_))
    ));
    assert_eq!(repo.list(false).unwrap().len(), 1);
}

#[test]
fn archived_projects_hidden_unless_requested() {
    let db = migrated();
    let repo = ProjectRepo::new(&db);
    let p = repo.create("Research", "#2BB3A3", false, None).unwrap();
    repo.set_archived(p.id, true).unwrap();
    assert!(repo.list(false).unwrap().is_empty());
    assert_eq!(repo.list(true).unwrap().len(), 1);
}

#[test]
fn deleting_project_with_entries_is_refused() {
    let db = migrated();
    let p = ProjectRepo::new(&db)
        .create("Meetings", "#8A949B", true, None)
        .unwrap();
    insert_finished_entry(&db, Some(p.id), &[]);
    assert!(matches!(
        ProjectRepo::new(&db).delete(p.id),
        Err(StoreError::ProjectHasEntries(_))
    ));
}

#[test]
fn deleting_tag_keeps_entries() {
    let db = migrated();
    let t = TagRepo::new(&db).create("backend").unwrap();
    let entry_id = insert_finished_entry(&db, None, &[t.id]);
    TagRepo::new(&db).delete(t.id).unwrap();
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM entries WHERE id = ?1", entry_id),
        1
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM entry_tags WHERE entry_id = ?1",
            entry_id
        ),
        0
    );
}

#[test]
fn migrate_twice_is_a_no_op() {
    let mut db = Database::open_in_memory().unwrap();
    db.migrate().unwrap();
    db.migrate().unwrap();
}

#[test]
fn deleting_a_missing_tag_is_not_found() {
    let db = migrated();
    assert!(matches!(
        TagRepo::new(&db).delete(tallyhour_core::types::ids::TagId(999)),
        Err(StoreError::NotFound)
    ));
}
