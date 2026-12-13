mod support;

use support::{draft, finished, migrated, tempdir};
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_store::database::Database;
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

#[test]
fn starting_a_timer_stops_the_previous_one() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Spec"), 1_000_000).unwrap();
    repo.start_timer(&draft("Review"), 4_600_000).unwrap();
    let running = repo.running().unwrap().unwrap();
    assert_eq!(running.description, "Review");
    let all = repo.list_between(0, 10_000_000).unwrap();
    assert_eq!(all.iter().filter(|e| e.end_utc_ms.is_none()).count(), 1);
    assert_eq!(
        all.iter()
            .find(|e| e.description == "Spec")
            .unwrap()
            .end_utc_ms,
        Some(4_600_000)
    );
}

#[test]
fn running_timer_survives_reopening_the_file() {
    let dir = tempdir();
    let path = dir.join("tallyhour.db");
    {
        let mut db = Database::open(&path).unwrap();
        db.migrate().unwrap();
        EntryRepo::new(&db)
            .start_timer(&draft("Spec"), 1_000)
            .unwrap();
    }
    let mut db = Database::open(&path).unwrap();
    db.migrate().unwrap();
    assert_eq!(
        EntryRepo::new(&db).running().unwrap().unwrap().description,
        "Spec"
    );
}

#[test]
fn stop_and_discard() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Spec"), 0).unwrap();
    let stopped = repo.stop_timer(5_400_000).unwrap().unwrap();
    assert_eq!(stopped.minutes(), Some(90));
    assert!(repo.running().unwrap().is_none());
    repo.start_timer(&draft("Oops"), 6_000_000).unwrap();
    assert!(repo.discard_running().unwrap());
    assert_eq!(repo.list_between(0, 10_000_000).unwrap().len(), 1);
}

#[test]
fn update_replaces_tags_and_rejects_end_before_start() {
    let db = migrated();
    let tag = TagRepo::new(&db).create("backend").unwrap();
    let repo = EntryRepo::new(&db);
    let e = repo.create(&finished("Spec", 0, 3_600_000)).unwrap();
    let mut d = finished("Spec", 0, 3_600_000);
    d.tag_ids = vec![tag.id];
    assert_eq!(repo.update(e.id, &d).unwrap().tag_ids, vec![tag.id]);
    assert!(repo.create(&finished("Bad", 3_600_000, 0)).is_err());
}

#[test]
fn create_rejects_open_drafts_and_invalid_ranges() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    assert!(matches!(
        repo.create(&draft("Open")),
        Err(StoreError::InvalidEntry(_))
    ));
    assert!(matches!(
        repo.create(&finished("Bad", 10, 5)),
        Err(StoreError::InvalidEntry(_))
    ));
}

#[test]
fn update_keeps_only_the_running_entry_open() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    let done = repo.create(&finished("Done", 0, 1_000)).unwrap();
    assert!(matches!(
        repo.update(done.id, &draft("Done")),
        Err(StoreError::InvalidEntry(_))
    ));
    let running = repo.start_timer(&draft("Run"), 5_000).unwrap();
    let mut d = draft("Renamed");
    d.start_utc_ms = 5_000;
    let updated = repo.update(running.id, &d).unwrap();
    assert_eq!(updated.description, "Renamed");
    assert_eq!(updated.end_utc_ms, None);
    assert!(matches!(
        repo.update(running.id, &finished("Bad", 5_000, 4_000)),
        Err(StoreError::InvalidEntry(_))
    ));
}

#[test]
fn stopping_clamps_end_to_start_and_get_delete_work() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Future"), 9_000).unwrap();
    let stopped = repo.stop_timer(1_000).unwrap().unwrap();
    assert_eq!(stopped.end_utc_ms, Some(9_000));
    assert!(repo.stop_timer(10_000).unwrap().is_none());
    repo.start_timer(&draft("Next"), 2_000).unwrap();
    assert_eq!(repo.get(stopped.id).unwrap(), stopped);
    repo.delete(stopped.id).unwrap();
    assert!(matches!(repo.get(stopped.id), Err(StoreError::NotFound)));
    assert!(matches!(repo.delete(stopped.id), Err(StoreError::NotFound)));
}

#[test]
fn list_between_is_half_open_newest_first() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.create(&finished("a", 0, 10)).unwrap();
    repo.create(&finished("b", 100, 110)).unwrap();
    repo.create(&finished("c", 200, 210)).unwrap();
    let names: Vec<_> = repo
        .list_between(0, 200)
        .unwrap()
        .into_iter()
        .map(|e| e.description)
        .collect();
    assert_eq!(names, ["b", "a"]);
}

#[test]
fn list_between_gives_each_entry_its_own_tags() {
    let db = migrated();
    let (a, b) = (
        TagRepo::new(&db).create("backend").unwrap(),
        TagRepo::new(&db).create("team").unwrap(),
    );
    let repo = EntryRepo::new(&db);
    let mut d1 = finished("One", 0, 60_000);
    d1.tag_ids = vec![a.id];
    let mut d2 = finished("Two", 120_000, 180_000);
    d2.tag_ids = vec![a.id, b.id];
    repo.create(&d1).unwrap();
    repo.create(&d2).unwrap();
    let listed = repo.list_between(0, 1_000_000).unwrap();
    assert_eq!(listed[0].tag_ids, vec![a.id, b.id]); // newest first
    assert_eq!(listed[1].tag_ids, vec![a.id]);
}

#[test]
fn earliest_start_tracks_the_oldest_finished_entry() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    assert_eq!(repo.earliest_start().unwrap(), None);
    repo.create(&finished("Late", 500_000, 560_000)).unwrap();
    repo.create(&finished("Early", 100_000, 160_000)).unwrap();
    assert_eq!(repo.earliest_start().unwrap(), Some(100_000));
}

#[test]
fn earliest_start_ignores_a_running_entry() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Forgotten"), 10_000).unwrap();
    assert_eq!(repo.earliest_start().unwrap(), None);
    repo.create(&finished("Done", 500_000, 560_000)).unwrap();
    assert_eq!(repo.earliest_start().unwrap(), Some(500_000));
}

#[test]
fn minutes_by_project_rounds_each_entry_and_skips_running_and_unassigned() {
    let db = migrated();
    let project = ProjectRepo::new(&db)
        .create("Platform", "#4C8DFF", true, None)
        .unwrap();
    let repo = EntryRepo::new(&db);
    let with_project = |draft: EntryDraft| EntryDraft {
        project_id: Some(project.id),
        ..draft
    };
    // 90 min 29 s rounds to 90; 30 s rounds half up to 1.
    repo.create(&with_project(finished("a", 0, 5_400_000 + 29_000)))
        .unwrap();
    repo.create(&with_project(finished("b", 10_000_000, 10_030_000)))
        .unwrap();
    repo.create(&finished("unassigned", 0, 3_600_000)).unwrap();
    repo.start_timer(&with_project(draft("running")), 20_000_000)
        .unwrap();
    let minutes = repo.minutes_by_project().unwrap();
    assert_eq!(minutes.get(&project.id), Some(&91));
    assert_eq!(minutes.len(), 1);
}

#[test]
fn latest_finished_ignores_the_running_entry() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    assert!(repo.latest_finished().unwrap().is_none());
    repo.create(&finished("old", 1_000, 2_000)).unwrap();
    let newer = repo.create(&finished("newer", 5_000, 6_000)).unwrap();
    repo.start_timer(&draft("running"), 9_000).unwrap();
    assert_eq!(repo.latest_finished().unwrap().unwrap().id, newer.id);
}

#[test]
fn latest_finished_prefers_the_greatest_start_over_the_greatest_id() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    let latest = repo.create(&finished("latest", 5_000, 6_000)).unwrap();
    repo.create(&finished("back-filled", 1_000, 2_000)).unwrap();
    assert_eq!(repo.latest_finished().unwrap().unwrap().id, latest.id);
}

#[test]
fn latest_finished_breaks_equal_starts_by_the_greater_id() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.create(&finished("first", 5_000, 6_000)).unwrap();
    let second = repo.create(&finished("second", 5_000, 7_000)).unwrap();
    assert_eq!(repo.latest_finished().unwrap().unwrap().id, second.id);
}
