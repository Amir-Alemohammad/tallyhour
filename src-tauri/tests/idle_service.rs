mod support;

use support::idle_desk::IdleDesk;
use support::tray_fixture::TrayFixture;
use support::utc;
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::IdleInbox;
use tallyhour_lib::types::{EntryKey, IdleChoice, IdlePeriod};
use tallyhour_lib::views::IdlePromptMapper;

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
    assert_eq!(
        (running.tag_names, running.billable),
        (vec!["backend".to_string()], false)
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
fn a_period_that_ended_before_the_start_is_refused() {
    let desk = IdleDesk::new();
    for choice in [IdleChoice::Keep, IdleChoice::Trim, IdleChoice::Stop] {
        let error = desk
            .service()
            .resolve(
                Some(IdleDesk::period((8, 30), (8, 50))),
                choice,
                IdleDesk::at(9, 5),
            )
            .unwrap_err();
        assert_eq!(error.to_string(), IdleDesk::STALE);
    }
    let running = desk.running().unwrap();
    assert_eq!(
        (running.start_utc_ms, running.end_utc_ms),
        (IdleDesk::at(9, 0), None)
    );
    assert_eq!(desk.entry_count(), 1);
}

#[test]
fn a_reused_id_with_another_start_is_refused_and_writes_nothing() {
    let desk = IdleDesk::new();
    let stale = IdleDesk::period((10, 0), (10, 20));
    let other = desk.restart(IdleDesk::at(10, 30));
    assert_eq!(other.id, stale.entry.id);
    for choice in [IdleChoice::Keep, IdleChoice::Trim, IdleChoice::Stop] {
        let error = desk
            .service()
            .resolve(Some(stale), choice, IdleDesk::at(10, 31))
            .unwrap_err();
        assert_eq!(error.to_string(), IdleDesk::STALE);
    }
    assert_eq!(desk.running(), Some(other));
    assert_eq!(desk.entry_count(), 1);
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
        entry: EntryKey {
            id: 999,
            start_ms: IdleDesk::at(9, 0),
        },
        ..IdleDesk::period((10, 0), (10, 20))
    };
    for period in [None, Some(other)] {
        for choice in [IdleChoice::Keep, IdleChoice::Trim, IdleChoice::Stop] {
            let error = desk
                .service()
                .resolve(period, choice, IdleDesk::at(10, 21))
                .unwrap_err();
            assert_eq!(error.to_string(), IdleDesk::STALE);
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
    assert_eq!(error.to_string(), IdleDesk::STALE);
    assert_eq!(desk.entry_count(), 1);
    assert!(desk.running().is_none());
}

#[test]
fn prompt_labels() {
    let running = TrayFixture::running_view(1, "Sprint", "Platform API", IdleDesk::at(9, 0));
    let view = IdlePromptMapper::view(
        4,
        &IdleDesk::period((10, 0), (10, 12)),
        &running,
        &FixedOffsetZone::new(210),
    );
    assert_eq!(
        (
            view.prompt_id,
            view.entry_id,
            view.entry_start_ms,
            view.away_minutes,
            view.away_label.as_str(),
            view.since_label.as_str(),
            view.project_name.as_str()
        ),
        (
            4,
            1,
            IdleDesk::at(9, 0),
            12,
            "12 min",
            "13:30",
            "Platform API"
        )
    );
    let zone = FixedOffsetZone::new(0);
    let overnight = IdlePromptMapper::view(
        1,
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
    let two_hours = IdlePromptMapper::view(1, &IdleDesk::period((10, 0), (12, 0)), &running, &zone);
    assert_eq!(
        (two_hours.away_minutes, two_hours.away_label.as_str()),
        (120, "2 h")
    );
    let ninety = IdlePromptMapper::view(1, &IdleDesk::period((10, 0), (11, 30)), &running, &zone);
    assert_eq!(ninety.away_label, "1 h 30 min");
}

#[test]
fn the_inbox_holds_one_prompt_and_numbers_each() {
    let desk = IdleDesk::new();
    let p1 = IdleDesk::period((10, 0), (10, 20));
    let p2 = IdleDesk::period((11, 0), (11, 30));
    let inbox = IdleInbox::default();
    assert!(!inbox.is_open());
    let view1 = desk.ask(&inbox, p1);
    assert!(inbox.is_open());
    assert_eq!(inbox.pending(), Some(view1.clone()));
    assert_eq!(inbox.period_of(view1.prompt_id), Some(p1));
    assert_eq!(inbox.period_of(view1.prompt_id + 1), None);
    assert!(!inbox.take_if(view1.prompt_id + 1)); // another prompt's answer clears nothing
    assert!(inbox.is_open());
    assert!(inbox.take_if(view1.prompt_id));
    assert!(!inbox.is_open());
    assert_eq!(inbox.pending(), None);
    assert!(!inbox.take_if(view1.prompt_id));
    let view2 = desk.ask(&inbox, p2);
    assert!(view2.prompt_id > view1.prompt_id);
}

#[test]
fn a_refused_put_leaves_the_waiting_prompt_unchanged() {
    let desk = IdleDesk::new();
    let p1 = IdleDesk::period((10, 0), (10, 20));
    let p2 = IdleDesk::period((11, 0), (11, 30));
    let inbox = IdleInbox::default();
    let first = desk.ask(&inbox, p1);
    let running = desk.running().unwrap();
    let refused = inbox.put(p2, |prompt_id| {
        IdlePromptMapper::view(prompt_id, &p2, &running, &desk.zone)
    });
    assert_eq!(refused, None);
    assert_eq!(inbox.pending(), Some(first.clone()));
    assert_eq!(inbox.period_of(first.prompt_id), Some(p1));
    assert!(inbox.take_if(first.prompt_id));
    let next = desk.ask(&inbox, p2);
    assert!(next.prompt_id > first.prompt_id);
}

#[test]
fn expire_unless_drops_only_a_prompt_that_does_not_match_the_running_entry() {
    let desk = IdleDesk::new();
    let period = IdleDesk::period((10, 0), (10, 20));
    let same = desk.running().unwrap();
    let inbox = IdleInbox::default();

    assert!(!inbox.expire_unless(None)); // nothing waits, nothing to drop
    assert!(!inbox.is_open());

    desk.ask(&inbox, period);
    assert!(!inbox.expire_unless(Some(&same)));
    assert!(inbox.is_open());

    let reused_id = TrayFixture::running_view(1, "Other", "Platform API", IdleDesk::at(9, 5));
    assert!(inbox.expire_unless(Some(&reused_id)));
    assert!(!inbox.is_open());

    desk.ask(&inbox, period);
    let other = TrayFixture::running_view(2, "Other", "Platform API", IdleDesk::at(9, 0));
    assert!(inbox.expire_unless(Some(&other)));
    assert!(!inbox.is_open());

    desk.ask(&inbox, period);
    assert!(inbox.expire_unless(None));
    assert_eq!(inbox.pending(), None);
}

#[test]
fn an_answer_that_fails_on_the_database_keeps_the_prompt() {
    let desk = IdleDesk::new();
    let inbox = IdleInbox::default();
    let prompt = desk.ask(&inbox, IdleDesk::period((10, 0), (10, 20)));
    desk.break_entries();
    let failed = desk.answer(
        &inbox,
        prompt.prompt_id,
        IdleChoice::Trim,
        IdleDesk::at(10, 21),
    );
    assert!(matches!(failed, Err(AppError::Database(_))), "{failed:?}");
    assert_eq!(inbox.pending(), Some(prompt.clone())); // still there to answer again
    desk.mend_entries();
    let trimmed = desk
        .answer(
            &inbox,
            prompt.prompt_id,
            IdleChoice::Trim,
            IdleDesk::at(10, 21),
        )
        .unwrap()
        .unwrap();
    assert_eq!(trimmed.start_utc_ms, IdleDesk::at(9, 20));
    assert_eq!(inbox.pending(), None);
}

#[test]
fn an_answer_to_an_earlier_prompt_is_refused_and_keeps_the_new_one() {
    let desk = IdleDesk::new();
    let inbox = IdleInbox::default();
    let p1 = desk.ask(&inbox, IdleDesk::period((10, 0), (10, 20)));
    desk.answer(&inbox, p1.prompt_id, IdleChoice::Keep, IdleDesk::at(10, 21))
        .unwrap();
    let p2 = desk.ask(&inbox, IdleDesk::period((11, 0), (11, 30))); // same entry
    for choice in [IdleChoice::Keep, IdleChoice::Trim, IdleChoice::Stop] {
        let error = desk
            .answer(&inbox, p1.prompt_id, choice, IdleDesk::at(11, 31))
            .unwrap_err();
        assert_eq!(error.to_string(), IdleDesk::STALE);
    }
    let running = desk.running().unwrap();
    assert_eq!(
        (running.start_utc_ms, running.end_utc_ms),
        (IdleDesk::at(9, 0), None)
    );
    assert_eq!(inbox.pending(), Some(p2));
}

#[test]
fn a_stale_answer_to_the_waiting_prompt_clears_it() {
    let desk = IdleDesk::new();
    let inbox = IdleInbox::default();
    let prompt = desk.ask(&inbox, IdleDesk::period((10, 0), (10, 20)));
    desk.stop(IdleDesk::at(10, 21)); // stopped from the tray while the dialog waits
    let error = desk
        .answer(
            &inbox,
            prompt.prompt_id,
            IdleChoice::Stop,
            IdleDesk::at(10, 22),
        )
        .unwrap_err();
    assert_eq!(error.to_string(), IdleDesk::STALE);
    assert_eq!(inbox.pending(), None);
    assert_eq!(desk.entry_count(), 1);
}
