mod support;

use support::idle_desk::IdleDesk;
use support::tray_fixture::TrayFixture;
use support::utc;
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::services::IdleInbox;
use tallyhour_lib::types::{IdleChoice, IdlePeriod};
use tallyhour_lib::views::IdlePromptMapper;

const STALE: &str = "The timer changed since you were away, so nothing was removed";

#[test]
fn keep_changes_nothing() {
    let desk = IdleDesk::new();
    let before = desk.running().unwrap();
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Keep,
            IdleDesk::at(10, 21),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (kept.id, kept.start_utc_ms, kept.end_utc_ms),
        (1, IdleDesk::at(9, 0), None)
    );
    assert_eq!(desk.running(), Some(before));
}

#[test]
fn trim_moves_the_start_forward_by_the_time_away() {
    let desk = IdleDesk::new();
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Trim,
            IdleDesk::at(10, 21),
        )
        .unwrap()
        .unwrap();
    assert_eq!(kept.start_utc_ms, IdleDesk::at(9, 20));
    assert_eq!(kept.end_utc_ms, None);
    let running = desk.running().unwrap();
    assert_eq!(
        (
            running.start_utc_ms,
            running.description.as_str(),
            running.project_name.as_str()
        ),
        (IdleDesk::at(9, 20), "Sprint", "Platform API")
    );
}

#[test]
fn trim_counts_only_time_after_the_start() {
    let desk = IdleDesk::new();
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((8, 50), (9, 30))),
            IdleChoice::Trim,
            IdleDesk::at(9, 31),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (kept.start_utc_ms, kept.end_utc_ms),
        (IdleDesk::at(9, 30), None)
    );
}

#[test]
fn trim_never_moves_the_start_past_now() {
    let desk = IdleDesk::new();
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Trim,
            IdleDesk::at(9, 10),
        )
        .unwrap()
        .unwrap();
    assert_eq!(kept.start_utc_ms, IdleDesk::at(9, 10));
}

#[test]
fn trim_never_moves_the_start_back_when_the_clock_was_set_back() {
    let desk = IdleDesk::new();
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Trim,
            IdleDesk::at(8, 30),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (kept.start_utc_ms, kept.end_utc_ms),
        (IdleDesk::at(9, 0), None)
    );
    assert_eq!(desk.running().unwrap().start_utc_ms, IdleDesk::at(9, 0));
}

#[test]
fn trim_of_a_period_that_ended_before_the_start_removes_nothing() {
    let desk = IdleDesk::new();
    // Cut to the 09:00 start, 08:30 to 08:50 has a negative length.
    let kept = desk
        .service()
        .resolve(
            Some(IdleDesk::period((8, 30), (8, 50))),
            IdleChoice::Trim,
            IdleDesk::at(9, 5),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (kept.start_utc_ms, kept.end_utc_ms),
        (IdleDesk::at(9, 0), None)
    );
}

#[test]
fn stop_ends_the_entry_when_the_idle_time_began() {
    let desk = IdleDesk::new();
    let stopped = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Stop,
            IdleDesk::at(10, 21),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (stopped.end_utc_ms, stopped.minutes),
        (Some(IdleDesk::at(10, 0)), Some(60))
    );
    assert!(desk.running().is_none());
    assert_eq!(desk.entry_count(), 1);
}

#[test]
fn stop_discards_an_entry_that_was_idle_throughout() {
    let desk = IdleDesk::new();
    let resolved = desk.service().resolve(
        Some(IdleDesk::period((8, 30), (9, 40))),
        IdleChoice::Stop,
        IdleDesk::at(9, 41),
    );
    assert_eq!(resolved.unwrap(), None);
    assert!(desk.running().is_none());
    assert_eq!(desk.entry_count(), 0);
}

#[test]
fn stop_discards_an_entry_with_under_half_a_minute_of_work() {
    let desk = IdleDesk::new();
    let since = IdleDesk::at(9, 0) + 20_000;
    let resolved = desk.service().resolve(
        Some(IdleDesk::span(since, IdleDesk::at(9, 30))),
        IdleChoice::Stop,
        IdleDesk::at(9, 31),
    );
    assert_eq!(resolved.unwrap(), None);
    assert!(desk.running().is_none());
    assert_eq!(desk.entry_count(), 0);
}

#[test]
fn stop_keeps_an_entry_with_half_a_minute_of_work() {
    let desk = IdleDesk::new();
    let since = IdleDesk::at(9, 0) + 30_000;
    let stopped = desk
        .service()
        .resolve(
            Some(IdleDesk::span(since, IdleDesk::at(9, 30))),
            IdleChoice::Stop,
            IdleDesk::at(9, 31),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        (stopped.end_utc_ms, stopped.minutes),
        (Some(since), Some(1))
    );
    assert_eq!(desk.entry_count(), 1);
}

#[test]
fn a_stale_period_is_refused_and_writes_nothing() {
    let desk = IdleDesk::new();
    let other = IdlePeriod {
        entry_id: 999,
        ..IdleDesk::period((10, 0), (10, 20))
    };
    for period in [None, Some(other)] {
        for choice in [IdleChoice::Keep, IdleChoice::Trim, IdleChoice::Stop] {
            let error = desk
                .service()
                .resolve(period, choice, IdleDesk::at(10, 21))
                .unwrap_err();
            assert_eq!(error.to_string(), STALE);
        }
    }
    let running = desk.running().unwrap();
    assert_eq!(
        (running.start_utc_ms, running.end_utc_ms),
        (IdleDesk::at(9, 0), None)
    );
    desk.stop(IdleDesk::at(10, 21));
    let error = desk
        .service()
        .resolve(
            Some(IdleDesk::period((10, 0), (10, 20))),
            IdleChoice::Trim,
            IdleDesk::at(10, 22),
        )
        .unwrap_err();
    assert_eq!(error.to_string(), STALE);
    assert_eq!(desk.entry_count(), 1);
    assert!(desk.running().is_none());
}

#[test]
fn prompt_labels() {
    let running = TrayFixture::running_view(1, "Sprint", "Platform API", IdleDesk::at(9, 0));
    let view = IdlePromptMapper::view(
        &IdleDesk::period((10, 0), (10, 12)),
        &running,
        &FixedOffsetZone::new(210),
    );
    assert_eq!(
        (
            view.entry_id,
            view.away_minutes,
            view.away_label.as_str(),
            view.since_label.as_str(),
            view.project_name.as_str()
        ),
        (1, 12, "12 min", "13:30", "Platform API")
    );
    let zone = FixedOffsetZone::new(0);
    let overnight = IdlePromptMapper::view(
        &IdleDesk::span(utc(2026, 12, 8, 18, 5), utc(2026, 12, 9, 8, 40)),
        &running,
        &zone,
    );
    assert_eq!(
        (
            overnight.away_minutes,
            overnight.away_label.as_str(),
            overnight.since_label.as_str()
        ),
        (875, "14 h 35 min", "Tue, Dec 8 18:05")
    );
    let two_hours = IdlePromptMapper::view(&IdleDesk::period((10, 0), (12, 0)), &running, &zone);
    assert_eq!(
        (two_hours.away_minutes, two_hours.away_label.as_str()),
        (120, "2 h")
    );
    let ninety = IdlePromptMapper::view(&IdleDesk::period((10, 0), (11, 30)), &running, &zone);
    assert_eq!(ninety.away_label, "1 h 30 min");
}

#[test]
fn the_inbox_holds_one_prompt() {
    let running = TrayFixture::running_view(1, "Sprint", "Platform API", IdleDesk::at(9, 0));
    let zone = FixedOffsetZone::new(0);
    let p1 = IdleDesk::period((10, 0), (10, 20));
    let p2 = IdleDesk::period((11, 0), (11, 30));
    let view1 = IdlePromptMapper::view(&p1, &running, &zone);
    let view2 = IdlePromptMapper::view(&p2, &running, &zone);
    let inbox = IdleInbox::default();
    assert!(!inbox.is_open());
    assert!(inbox.put(p1, view1.clone()));
    assert!(inbox.is_open());
    assert!(!inbox.put(p2, view2));
    assert_eq!(inbox.pending(), Some(view1));
    assert_eq!(inbox.take(), Some(p1));
    assert!(!inbox.is_open());
    assert_eq!(inbox.pending(), None);
    assert_eq!(inbox.take(), None);
}
