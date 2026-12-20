mod support;

use support::{fields, migrated, utc};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::TimerService;
use tallyhour_lib::types::EntryFields;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

#[test]
fn start_while_running_stops_previous_and_continue_copies_fields() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = TimerService::new(&db, &zone);
    let p = ProjectRepo::new(&db)
        .create("Platform API", "#4C8DFF", true, None)
        .unwrap();
    let a = svc
        .start(
            &EntryFields {
                project_id: Some(p.id.0),
                ..fields("Spec")
            },
            utc(2026, 12, 11, 9, 0),
        )
        .unwrap();
    svc.start(&fields("Review"), utc(2026, 12, 11, 10, 0))
        .unwrap();
    let cont = svc.continue_entry(a.id, utc(2026, 12, 11, 11, 0)).unwrap();
    assert_eq!(
        (
            cont.description.as_str(),
            cont.project_name.as_str(),
            cont.to
        ),
        ("Spec", "Platform API", None)
    );
    let all = EntryRepo::new(&db).list_between(0, i64::MAX).unwrap();
    assert_eq!(all.iter().filter(|e| e.end_utc_ms.is_none()).count(), 1);
}

#[test]
fn update_running_keeps_start_and_stays_open() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = TimerService::new(&db, &zone);
    assert_eq!(svc.update_running(&fields("x")).unwrap(), None);
    let started = svc.start(&fields("Spec"), utc(2026, 12, 11, 9, 0)).unwrap();
    let renamed = svc.update_running(&fields("Renamed")).unwrap().unwrap();
    assert_eq!(
        (
            renamed.start_utc_ms,
            renamed.end_utc_ms,
            renamed.description.as_str()
        ),
        (started.start_utc_ms, None, "Renamed")
    );
}

#[test]
fn stop_discard_and_unknown_continue() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = TimerService::new(&db, &zone);
    assert_eq!(svc.stop(0).unwrap(), None);
    svc.start(&fields("Spec"), utc(2026, 12, 11, 9, 0)).unwrap();
    assert_eq!(
        svc.stop(utc(2026, 12, 11, 10, 24))
            .unwrap()
            .unwrap()
            .duration_label,
        "1:24:00"
    );
    svc.start(&fields("Oops"), utc(2026, 12, 11, 11, 0))
        .unwrap();
    assert!(svc.discard().unwrap());
    assert!(!svc.discard().unwrap());
    assert!(matches!(
        svc.continue_entry(999, 0),
        Err(AppError::NotFound)
    ));
}

#[test]
fn running_returns_the_open_entry() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = TimerService::new(&db, &zone);
    assert_eq!(svc.running().unwrap(), None);
    let started = svc.start(&fields("Spec"), utc(2026, 12, 11, 9, 0)).unwrap();
    assert_eq!(svc.running().unwrap(), Some(started));
}

#[test]
fn start_last_continues_the_latest_entry_or_starts_blank() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let service = TimerService::new(&db, &zone);
    let blank = service.start_last(utc(2026, 12, 9, 9, 0)).unwrap();
    assert_eq!(
        (blank.description.as_str(), blank.project_id, blank.billable),
        ("", None, true)
    );
    service.stop(utc(2026, 12, 9, 10, 0)).unwrap();
    let project = ProjectRepo::new(&db)
        .create("Platform API", "#4C8DFF", true, None)
        .unwrap();
    let tag = TagRepo::new(&db).create("backend").unwrap();
    service
        .start(
            &EntryFields {
                project_id: Some(project.id.0),
                tag_ids: vec![tag.id.0],
                billable: false,
                ..fields("Sprint")
            },
            utc(2026, 12, 9, 10, 0),
        )
        .unwrap();
    service.stop(utc(2026, 12, 9, 11, 0)).unwrap();
    let next = service.start_last(utc(2026, 12, 9, 12, 0)).unwrap();
    assert_eq!(
        (
            next.description.as_str(),
            next.project_id,
            next.tag_ids.clone(),
            next.billable
        ),
        ("Sprint", Some(project.id.0), vec![tag.id.0], false)
    );
    assert_eq!(next.start_utc_ms, utc(2026, 12, 9, 12, 0));
    let again = service.start_last(utc(2026, 12, 9, 12, 5)).unwrap();
    assert_eq!(again.id, next.id);
    let all = EntryRepo::new(&db).list_between(0, i64::MAX).unwrap();
    assert_eq!(all.len(), 3);
}
