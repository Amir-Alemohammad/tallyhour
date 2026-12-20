mod support;

use support::{d, fields, migrated, span, utc};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{EntryService, TimerService};
use tallyhour_lib::types::EntryFields;

#[test]
fn create_from_local_span_and_overnight() {
    let db = migrated();
    let zone = FixedOffsetZone::new(60);
    let svc = EntryService::new(&db, &zone);
    let v = svc
        .create(&fields("Spec"), &span("2026-12-11", "09:00", "10:30"))
        .unwrap();
    assert_eq!(
        (v.start_utc_ms, v.minutes, v.from.as_str()),
        (utc(2026, 12, 11, 8, 0), Some(90), "09:00")
    );
    let night = svc
        .create(&fields("Deploy"), &span("2026-12-11", "23:30", "01:15"))
        .unwrap();
    assert_eq!(
        (night.minutes, night.date.as_str()),
        (Some(105), "2026-12-11")
    );
}

#[test]
fn bad_spans_are_invalid_input() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    assert!(matches!(
        svc.create(&fields("x"), &span("2026-12-11", "9:3x", "10:00")),
        Err(AppError::InvalidInput(_))
    ));
    assert!(matches!(
        svc.create(&fields("x"), &span("2026-12-11", "09:00", "09:00")),
        Err(AppError::InvalidInput(_))
    ));
}

#[test]
fn update_without_span_keeps_a_26_hour_entry_intact() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    let long = svc
        .restore(
            &fields("Forgot to stop"),
            utc(2026, 12, 9, 9, 0),
            utc(2026, 12, 10, 11, 0),
        )
        .unwrap();
    let edited = svc.update(long.id, &fields("Release prep"), None).unwrap();
    assert_eq!(
        (edited.start_utc_ms, edited.end_utc_ms, edited.minutes),
        (long.start_utc_ms, long.end_utc_ms, Some(1560))
    );
    assert_eq!(edited.description, "Release prep");
}

#[test]
fn update_with_span_moves_the_entry_and_refuses_a_running_one() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    let v = svc
        .create(&fields("Spec"), &span("2026-12-11", "09:00", "10:00"))
        .unwrap();
    let moved = svc
        .update(
            v.id,
            &fields("Spec"),
            Some(&span("2026-12-10", "13:00", "14:30")),
        )
        .unwrap();
    assert_eq!(
        (
            moved.date.as_str(),
            moved.range_label.as_str(),
            moved.minutes
        ),
        ("2026-12-10", "13:00 – 14:30", Some(90))
    );
    let running = TimerService::new(&db, &zone)
        .start(&fields("Run"), utc(2026, 12, 11, 11, 0))
        .unwrap();
    let refused = svc.update(
        running.id,
        &fields("Run"),
        Some(&span("2026-12-11", "11:00", "12:00")),
    );
    assert_eq!(
        refused,
        Err(AppError::InvalidInput(
            "Stop the timer before changing its times".to_string()
        ))
    );
    assert_eq!(svc.update(999, &fields("x"), None), Err(AppError::NotFound));
}

#[test]
fn delete_then_restore_keeps_times() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    let v = svc
        .create(&fields("Spec"), &span("2026-12-11", "09:00", "10:00"))
        .unwrap();
    let gone = svc.delete(v.id).unwrap();
    assert_eq!(svc.delete(v.id), Err(AppError::NotFound));
    let back = svc
        .restore(
            &EntryFields::of_view(&gone),
            gone.start_utc_ms,
            gone.end_utc_ms.unwrap(),
        )
        .unwrap();
    assert_eq!(
        (
            back.start_utc_ms,
            back.end_utc_ms,
            back.description.as_str()
        ),
        (v.start_utc_ms, v.end_utc_ms, "Spec")
    );
}

#[test]
fn week_total_and_recent_window() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    svc.create(&fields("Mon"), &span("2026-12-07", "09:00", "11:00"))
        .unwrap(); // 120, this week
    svc.create(&fields("Fri"), &span("2026-12-11", "09:00", "10:30"))
        .unwrap(); // 90, this week
    svc.create(&fields("Sun"), &span("2026-12-06", "10:00", "11:00"))
        .unwrap(); // 60, last week
    svc.create(&fields("Old"), &span("2026-11-21", "10:00", "11:00"))
        .unwrap(); // 20 days back
    TimerService::new(&db, &zone)
        .start(&fields("Run"), utc(2026, 12, 11, 11, 0))
        .unwrap();
    assert_eq!(svc.week_total(d(2026, 12, 11)).unwrap().seconds, 210 * 60);
    let r14 = svc.recent(d(2026, 12, 11), 14).unwrap();
    assert_eq!((r14.days.len(), r14.has_more), (3, true));
    let r28 = svc.recent(d(2026, 12, 11), 28).unwrap();
    assert_eq!((r28.days.len(), r28.has_more), (4, false));
}

#[test]
fn recent_clamps_day_count_and_ignores_an_old_running_timer() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    TimerService::new(&db, &zone)
        .start(&fields("Forgotten"), utc(2020, 1, 1, 9, 0))
        .unwrap();
    let r = svc.recent(d(2026, 12, 11), 0).unwrap();
    assert_eq!((r.day_count, r.days.len(), r.has_more), (1, 0, false));
    let capped = svc.recent(d(2026, 12, 11), u32::MAX).unwrap();
    assert_eq!((capped.day_count, capped.has_more), (3660, false));
}

#[test]
fn week_total_splits_weeks_at_local_midnight_in_utc_plus_3_30() {
    let db = migrated();
    let zone = FixedOffsetZone::new(210);
    let svc = EntryService::new(&db, &zone);
    svc.create(&fields("Sun late"), &span("2026-12-13", "23:30", "23:45"))
        .unwrap(); // 20:00 UTC Sunday: this week
    svc.create(&fields("Mon early"), &span("2026-12-14", "00:30", "01:00"))
        .unwrap(); // 21:00 UTC Sunday, but local Monday: next week
    assert_eq!(svc.week_total(d(2026, 12, 13)).unwrap().seconds, 15 * 60);
    assert_eq!(svc.week_total(d(2026, 12, 14)).unwrap().seconds, 30 * 60);
}

#[test]
fn week_total_sums_whole_seconds() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let svc = EntryService::new(&db, &zone);
    for start in [utc(2026, 12, 8, 9, 0), utc(2026, 12, 8, 10, 0)] {
        svc.restore(&fields("Half"), start, start + 30_000).unwrap();
    }
    assert_eq!(svc.week_total(d(2026, 12, 11)).unwrap().seconds, 60);
}
