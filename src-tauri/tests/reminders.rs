mod support;

use chrono::NaiveTime;
use support::reminder_fixture::ReminderFixture;
use tallyhour_core::types::TrackingSettings;
use tallyhour_lib::services::{LongTimerWatch, StartReminder};
use tallyhour_lib::types::Notice;
use tallyhour_lib::views::NoticeFactory;

#[test]
fn reminds_once_on_a_weekday_at_the_time() {
    let mut reminder = StartReminder::default();
    let settings = TrackingSettings::default();
    assert!(!reminder.due(ReminderFixture::at(14, 9, 29), &settings, false));
    assert!(reminder.due(ReminderFixture::at(14, 9, 30), &settings, false));
    assert!(!reminder.due(ReminderFixture::at(14, 9, 31), &settings, false));
    assert!(reminder.due(ReminderFixture::at(15, 9, 30), &settings, false));
}

#[test]
fn never_on_weekends_or_when_switched_off() {
    let settings = TrackingSettings::default();
    let mut reminder = StartReminder::default();
    assert!(!reminder.due(ReminderFixture::at(12, 9, 30), &settings, false));
    assert!(!reminder.due(ReminderFixture::at(13, 9, 30), &settings, false));
    let off = TrackingSettings {
        start_reminder: false,
        ..settings
    };
    assert!(!reminder.due(ReminderFixture::at(14, 9, 30), &off, false));
}

#[test]
fn a_late_wake_reminds_inside_the_window_only() {
    let settings = TrackingSettings::default();
    for (h, m, expected) in [(9, 45, true), (11, 29, true), (11, 31, false)] {
        let mut reminder = StartReminder::default();
        assert_eq!(
            reminder.due(ReminderFixture::at(14, h, m), &settings, false),
            expected,
            "{h}:{m}"
        );
    }
}

#[test]
fn a_running_timer_at_the_time_handles_the_day() {
    let mut reminder = StartReminder::default();
    let settings = TrackingSettings::default();
    assert!(!reminder.due(ReminderFixture::at(14, 9, 30), &settings, true));
    assert!(!reminder.due(ReminderFixture::at(14, 9, 40), &settings, false));
}

#[test]
fn changing_the_time_after_it_fired_does_not_fire_again_that_day() {
    let mut reminder = StartReminder::default();
    let settings = TrackingSettings::default();
    assert!(reminder.due(ReminderFixture::at(14, 9, 30), &settings, false));
    let later = TrackingSettings {
        reminder_time: NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
        ..settings
    };
    assert!(!reminder.due(ReminderFixture::at(14, 10, 0), &later, false));
}

#[test]
fn long_timer_warns_once_per_entry_and_on_start_up() {
    let mut watch = LongTimerWatch::default();
    let settings = TrackingSettings::default();
    let entry = ReminderFixture::running(1);
    assert_eq!(
        watch.due(ReminderFixture::after(599), Some(&entry), &settings),
        None
    );
    assert_eq!(
        watch.due(ReminderFixture::after(600), Some(&entry), &settings),
        Some(600)
    );
    assert_eq!(
        watch.due(ReminderFixture::after(601), Some(&entry), &settings),
        None
    );
    let next = ReminderFixture::running(2);
    assert_eq!(
        watch.due(ReminderFixture::after(700), Some(&next), &settings),
        Some(700)
    );
    assert_eq!(
        LongTimerWatch::default().due(ReminderFixture::after(720), Some(&entry), &settings),
        Some(720)
    );
}

#[test]
fn long_timer_stays_quiet_when_off_or_nothing_runs() {
    let mut watch = LongTimerWatch::default();
    let entry = ReminderFixture::running(1);
    let off = TrackingSettings {
        long_timer_warning: false,
        ..TrackingSettings::default()
    };
    assert_eq!(
        watch.due(ReminderFixture::after(900), Some(&entry), &off),
        None
    );
    assert_eq!(
        watch.due(
            ReminderFixture::after(900),
            None,
            &TrackingSettings::default()
        ),
        None
    );
}

#[test]
fn a_reused_entry_id_with_a_new_start_is_warned_again() {
    let mut watch = LongTimerWatch::default();
    let settings = TrackingSettings::default();
    let first = ReminderFixture::running(1);
    assert_eq!(
        watch.due(ReminderFixture::after(600), Some(&first), &settings),
        Some(600)
    );
    let mut reused = ReminderFixture::running(1);
    reused.start_utc_ms = ReminderFixture::after(650);
    assert_eq!(
        watch.due(ReminderFixture::after(1250), Some(&reused), &settings),
        Some(600)
    );
    assert_eq!(
        watch.due(ReminderFixture::after(1251), Some(&reused), &settings),
        None
    );
}

#[test]
fn notice_copy() {
    assert_eq!(
        NoticeFactory::start(NaiveTime::from_hms_opt(9, 30, 0).unwrap()),
        Notice {
            title: "Time to start tracking".into(),
            body: "It's past 09:30 and no timer is running.".into()
        }
    );
    assert_eq!(
        NoticeFactory::long_timer(&ReminderFixture::running(1), 600).body,
        "The timer on Platform API has run for 10:00. Stop it if you forgot."
    );
    assert_eq!(
        NoticeFactory::long_timer(&ReminderFixture::running(1), 600).title,
        "Timer still running"
    );
}

#[test]
fn the_window_ends_just_before_two_hours_after_the_time() {
    let settings = TrackingSettings::default();
    let mut reminder = StartReminder::default();
    assert!(!reminder.due(ReminderFixture::at(14, 11, 30), &settings, false));
    assert!(reminder.due(ReminderFixture::at(15, 11, 29), &settings, false));
}

#[test]
fn a_late_evening_time_does_not_wrap_past_midnight() {
    let settings = TrackingSettings {
        reminder_time: NaiveTime::from_hms_opt(23, 30, 0).unwrap(),
        ..TrackingSettings::default()
    };
    let mut reminder = StartReminder::default();
    assert!(!reminder.due(ReminderFixture::at(15, 0, 10), &settings, false));
    assert!(reminder.due(ReminderFixture::at(15, 23, 30), &settings, false));
}
