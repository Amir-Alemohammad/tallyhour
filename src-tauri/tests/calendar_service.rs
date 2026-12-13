mod support;

use support::{migrated, CalendarSupport as C};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::services::CalendarService;

#[test]
fn this_week_holds_saved_entries_and_the_running_one() {
    let db = C::seeded();
    let zone = FixedOffsetZone::new(210);
    let w = CalendarService::new(&db, &zone)
        .week(0, C::clock())
        .unwrap();
    assert_eq!((w.offset, w.label.as_str()), (0, "Dec 7 – Dec 13, 2026"));
    assert_eq!(w.days[1].blocks[0].label, "Spec");
    assert!(w.days[2].blocks[0].live.is_some());
    assert_eq!(w.days.iter().map(|d| d.blocks.len()).sum::<usize>(), 2);
}

#[test]
fn other_weeks_by_offset() {
    let db = C::seeded();
    let zone = FixedOffsetZone::new(210);
    let svc = CalendarService::new(&db, &zone);
    let last = svc.week(-1, C::clock()).unwrap();
    assert_eq!(
        (last.label.as_str(), last.days[1].blocks[0].label.as_str()),
        ("Nov 30 – Dec 6, 2026", "Old")
    );
    assert!(last
        .days
        .iter()
        .flat_map(|d| &d.blocks)
        .all(|b| b.live.is_none()));
    let next = svc.week(1, C::clock()).unwrap();
    assert_eq!(next.label, "Dec 14 – Dec 20, 2026");
    assert!(next.days.iter().all(|d| d.blocks.is_empty()));
}

#[test]
fn huge_offsets_are_clamped() {
    let zone = FixedOffsetZone::new(210);
    let w = CalendarService::new(&migrated(), &zone)
        .week(i32::MAX, C::clock())
        .unwrap();
    assert_eq!(w.offset, 10_000);
}
