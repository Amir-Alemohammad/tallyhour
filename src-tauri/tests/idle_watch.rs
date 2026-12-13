mod support;

use support::idle_fixture::IdleFixture;
use tallyhour_core::constants::{MILLIS_PER_HOUR, MILLIS_PER_MINUTE};
use tallyhour_lib::services::IdleWatch;

#[test]
fn an_active_user_is_never_asked() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    for (second, idle_ms) in [(0, 0), (1, 400), (2, 1_000), (3, 0), (5, 900)] {
        assert_eq!(
            watch.observe(
                t + second * 1_000,
                Some(idle_ms),
                Some(&entry),
                IdleFixture::MIN
            ),
            None
        );
    }
}

#[test]
fn away_then_back_gives_one_period() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(600_000), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 1_000, Some(601_000), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 120_000, Some(2_000), Some(&entry), IdleFixture::MIN),
        Some(IdleFixture::period(t - 600_000, t + 118_000))
    );
    assert_eq!(
        watch.observe(t + 121_000, Some(3_000), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn a_sleep_gap_counts_even_without_an_idle_source() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let eight_hours = 8 * MILLIS_PER_HOUR;
    let mut watch = IdleWatch::default();
    watch.observe(t, None, Some(&entry), IdleFixture::MIN);
    assert_eq!(
        watch.observe(t + eight_hours, None, Some(&entry), IdleFixture::MIN),
        Some(IdleFixture::period(t, t + eight_hours))
    );
}

#[test]
fn a_short_hiccup_is_not_a_sleep() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(0), Some(&entry), IdleFixture::MIN);
    assert_eq!(
        watch.observe(t + 5_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn a_clock_set_back_is_ignored() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(0), Some(&entry), IdleFixture::MIN);
    assert_eq!(
        watch.observe(t - MILLIS_PER_HOUR, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn a_switched_off_watch_never_asks() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    let two_hours = (2 * MILLIS_PER_HOUR).unsigned_abs();
    assert_eq!(watch.observe(t, Some(two_hours), Some(&entry), None), None);
    assert_eq!(
        watch.observe(t + 1_000, Some(500), Some(&entry), None),
        None
    );
}

#[test]
fn no_running_timer_never_asks() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(700_000), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 1_000, Some(701_000), None, IdleFixture::MIN),
        None
    );
    // The away state was cleared, so returning on the same entry later asks nothing.
    assert_eq!(
        watch.observe(t + 2_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn away_on_one_entry_never_asks_about_another() {
    let entry = IdleFixture::entry();
    let other = IdleFixture::entry_started(8, IdleFixture::t() - MILLIS_PER_HOUR);
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(700_000), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 1_000, Some(500), Some(&other), IdleFixture::MIN),
        None
    );
}

#[test]
fn away_time_before_the_entry_started_does_not_count() {
    let t = IdleFixture::t();
    let late = IdleFixture::entry_started(9, t - 300_000);
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(1_200_000), Some(&late), IdleFixture::MIN);
    // 359 s from the start of the entry to the return is under 10 min.
    assert_eq!(
        watch.observe(t + 60_000, Some(1_000), Some(&late), IdleFixture::MIN),
        None
    );
}

#[test]
fn pause_forgets_the_away_state_without_a_gap() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(700_000), Some(&entry), IdleFixture::MIN);
    watch.pause(t + 1_000);
    assert_eq!(
        watch.observe(t + 2_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn a_pause_longer_than_the_threshold_is_not_taken_for_sleep() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.pause(t);
    watch.pause(t + 700_000);
    assert_eq!(
        watch.observe(t + 701_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn within_cuts_the_part_before_the_start() {
    let period = IdleFixture::period(1_000, 9_000);
    assert_eq!(period.within(4_000), IdleFixture::period(4_000, 9_000));
    assert_eq!(period.within(500), period);
}

#[test]
fn a_zero_minute_threshold_is_off() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    let off = Some(0);
    assert_eq!(watch.observe(t, None, Some(&entry), off), None);
    assert_eq!(watch.observe(t + 1_000, None, Some(&entry), off), None);
    assert_eq!(watch.observe(t + 2_000, Some(0), Some(&entry), off), None);
    assert_eq!(
        watch.observe(t + MILLIS_PER_HOUR, None, Some(&entry), off),
        None
    );
}

#[test]
fn a_sleep_gap_of_exactly_the_threshold_counts() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let threshold = i64::from(IdleFixture::THRESHOLD) * MILLIS_PER_MINUTE;
    let mut watch = IdleWatch::default();
    watch.observe(t, None, Some(&entry), IdleFixture::MIN);
    assert_eq!(
        watch.observe(t + threshold, None, Some(&entry), IdleFixture::MIN),
        Some(IdleFixture::period(t, t + threshold))
    );
    let mut short = IdleWatch::default();
    short.observe(t, None, Some(&entry), IdleFixture::MIN);
    assert_eq!(
        short.observe(t + threshold - 1, None, Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn an_idle_length_of_exactly_the_threshold_counts() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(600_000), Some(&entry), IdleFixture::MIN);
    // Back with 1 s idle at t + 1 s: away from t - 10 min to t, exactly 10 min.
    assert_eq!(
        watch.observe(t + 1_000, Some(1_000), Some(&entry), IdleFixture::MIN),
        Some(IdleFixture::period(t - 600_000, t))
    );
}

#[test]
fn an_idle_length_just_under_the_threshold_is_not_asked() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(600_000), Some(&entry), IdleFixture::MIN);
    // Back with 1.001 s idle at t + 1 s: away from t - 10 min to t - 1 ms.
    assert_eq!(
        watch.observe(t + 1_000, Some(1_001), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn idle_then_sleep_gives_one_period_from_the_first_idle_moment() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let eight_hours = 8 * MILLIS_PER_HOUR;
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(700_000), Some(&entry), IdleFixture::MIN),
        None
    );
    // The laptop sleeps; on wake the idle source restarted from zero.
    assert_eq!(
        watch.observe(t + eight_hours, Some(2_000), Some(&entry), IdleFixture::MIN),
        Some(IdleFixture::period(t - 700_000, t + eight_hours - 2_000))
    );
    assert_eq!(
        watch.observe(
            t + eight_hours + 1_000,
            Some(0),
            Some(&entry),
            IdleFixture::MIN
        ),
        None
    );
}

#[test]
fn switched_off_while_away_then_on_again_asks_nothing() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(700_000), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 1_000, Some(500), Some(&entry), None),
        None
    );
    assert_eq!(
        watch.observe(t + 2_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn a_normal_tick_after_a_clock_set_back_is_not_asked() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let back = t - MILLIS_PER_HOUR;
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(0), Some(&entry), IdleFixture::MIN);
    assert_eq!(
        watch.observe(back, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(back + 1_000, Some(0), Some(&entry), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(back + 2_000, None, Some(&entry), IdleFixture::MIN),
        None
    );
}

#[test]
fn away_on_an_entry_never_asks_about_a_new_one_that_reused_its_id() {
    let t = IdleFixture::t();
    let first = IdleFixture::entry();
    let reused = IdleFixture::entry_started(IdleFixture::ENTRY_ID, t - 20 * MILLIS_PER_MINUTE);
    let mut watch = IdleWatch::default();
    assert_eq!(
        watch.observe(t, Some(700_000), Some(&first), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 1_000, Some(500), Some(&reused), IdleFixture::MIN),
        None
    );
    // From there the new entry is watched as usual.
    assert_eq!(
        watch.observe(t + 2_000, Some(0), Some(&reused), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 702_000, Some(700_000), Some(&reused), IdleFixture::MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 703_000, Some(0), Some(&reused), IdleFixture::MIN),
        Some(IdleFixture::period_of(&reused, t + 2_000, t + 703_000))
    );
}
