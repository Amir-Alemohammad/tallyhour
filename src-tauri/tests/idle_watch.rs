mod support;

use support::idle_fixture::IdleFixture;
use tallyhour_lib::services::IdleWatch;

const MIN: Option<u32> = Some(IdleFixture::THRESHOLD);

#[test]
fn an_active_user_is_never_asked() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    for (second, idle_ms) in [(0, 0), (1, 400), (2, 1_000), (3, 0), (5, 900)] {
        assert_eq!(
            watch.observe(t + second * 1_000, Some(idle_ms), Some(&entry), MIN),
            None
        );
    }
}

#[test]
fn away_then_back_gives_one_period() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(watch.observe(t, Some(600_000), Some(&entry), MIN), None);
    assert_eq!(
        watch.observe(t + 1_000, Some(601_000), Some(&entry), MIN),
        None
    );
    assert_eq!(
        watch.observe(t + 120_000, Some(2_000), Some(&entry), MIN),
        Some(IdleFixture::period(t - 600_000, t + 118_000))
    );
    assert_eq!(
        watch.observe(t + 121_000, Some(3_000), Some(&entry), MIN),
        None
    );
}

#[test]
fn a_sleep_gap_counts_even_without_an_idle_source() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let eight_hours = 8 * 3_600_000;
    let mut watch = IdleWatch::default();
    watch.observe(t, None, Some(&entry), MIN);
    assert_eq!(
        watch.observe(t + eight_hours, None, Some(&entry), MIN),
        Some(IdleFixture::period(t, t + eight_hours))
    );
}

#[test]
fn a_short_hiccup_is_not_a_sleep() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(0), Some(&entry), MIN);
    assert_eq!(watch.observe(t + 5_000, Some(0), Some(&entry), MIN), None);
}

#[test]
fn a_clock_set_back_is_ignored() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(0), Some(&entry), MIN);
    assert_eq!(
        watch.observe(t - 3_600_000, Some(0), Some(&entry), MIN),
        None
    );
}

#[test]
fn a_switched_off_watch_never_asks() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    let two_hours = 2 * 3_600_000;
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
    assert_eq!(watch.observe(t, Some(700_000), Some(&entry), MIN), None);
    assert_eq!(watch.observe(t + 1_000, Some(701_000), None, MIN), None);
    // The away state was cleared, so returning on the same entry later asks nothing.
    assert_eq!(watch.observe(t + 2_000, Some(0), Some(&entry), MIN), None);
}

#[test]
fn away_on_one_entry_never_asks_about_another() {
    let entry = IdleFixture::entry();
    let other = IdleFixture::entry_started(8, IdleFixture::t() - 3_600_000);
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    assert_eq!(watch.observe(t, Some(700_000), Some(&entry), MIN), None);
    assert_eq!(watch.observe(t + 1_000, Some(500), Some(&other), MIN), None);
}

#[test]
fn away_time_before_the_entry_started_does_not_count() {
    let t = IdleFixture::t();
    let late = IdleFixture::entry_started(9, t - 300_000);
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(1_200_000), Some(&late), MIN);
    // 359 s from the start of the entry to the return is under 10 min.
    assert_eq!(
        watch.observe(t + 60_000, Some(1_000), Some(&late), MIN),
        None
    );
}

#[test]
fn pause_forgets_the_away_state_without_a_gap() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.observe(t, Some(700_000), Some(&entry), MIN);
    watch.pause(t + 1_000);
    assert_eq!(watch.observe(t + 2_000, Some(0), Some(&entry), MIN), None);
}

#[test]
fn a_pause_longer_than_the_threshold_is_not_taken_for_sleep() {
    let entry = IdleFixture::entry();
    let t = IdleFixture::t();
    let mut watch = IdleWatch::default();
    watch.pause(t);
    watch.pause(t + 700_000);
    assert_eq!(watch.observe(t + 701_000, Some(0), Some(&entry), MIN), None);
}

#[test]
fn within_cuts_the_part_before_the_start() {
    let period = IdleFixture::period(1_000, 9_000);
    assert_eq!(period.within(4_000), IdleFixture::period(4_000, 9_000));
    assert_eq!(period.within(500), period);
}
