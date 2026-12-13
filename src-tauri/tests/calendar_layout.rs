mod support;

use support::CalendarSupport as C;
use tallyhour_lib::types::LiveGrowth;
use tallyhour_lib::views::CalendarWindow;

#[test]
fn window_hours_and_size() {
    let hours = CalendarWindow::hours();
    assert_eq!((hours.len(), CalendarWindow::minutes()), (13, 780));
    assert_eq!(
        (hours[0].from.as_str(), hours[0].to.as_str()),
        ("07:00", "08:00")
    );
    assert_eq!(
        (hours[12].from.as_str(), hours[12].to.as_str()),
        ("19:00", "20:00")
    );
}

#[test]
fn inside_and_partly_outside_the_window() {
    assert_eq!(
        C::span((8, 9, 0), (8, 10, 30)),
        C::block_span(120, 90, 90, false, false)
    );
    assert_eq!(
        C::span((8, 6, 0), (8, 8, 0)),
        C::block_span(0, 60, 60, true, false)
    );
    assert_eq!(
        C::span((8, 19, 0), (8, 21, 0)),
        C::block_span(720, 60, 60, false, true)
    );
    // crosses midnight
    assert_eq!(
        C::span((8, 18, 0), (9, 2, 0)),
        C::block_span(660, 120, 120, false, true)
    );
}

#[test]
fn wholly_outside_or_short_entries_get_the_minimum_at_the_edge() {
    assert_eq!(
        C::span((8, 5, 0), (8, 6, 30)),
        C::block_span(0, 30, 0, true, false)
    );
    assert_eq!(
        C::span((8, 22, 0), (9, 1, 30)),
        C::block_span(750, 30, 0, false, true)
    );
    assert_eq!(
        C::span((8, 10, 0), (8, 10, 5)),
        C::block_span(180, 30, 5, false, false)
    );
    assert_eq!(
        C::span((8, 19, 50), (8, 19, 58)),
        C::block_span(750, 30, 8, false, false)
    );
}

#[test]
fn a_wall_clock_that_goes_backwards_does_not_panic() {
    // fall-back: 02:30 first pass to 02:15 second pass
    assert_eq!(
        C::span((8, 2, 30), (8, 2, 15)),
        C::block_span(0, 30, 0, true, false)
    );
}

#[test]
fn growth_is_bounded_by_the_window_end() {
    let s = C::span((8, 9, 12), (8, 10, 12));
    assert_eq!(
        CalendarWindow::growth(&s),
        LiveGrowth {
            visible_minutes: 60,
            limit_minutes: 648
        }
    );
}

#[test]
fn window_edges_are_cut_only_when_the_entry_crosses_them() {
    assert_eq!(
        C::span((8, 19, 0), (8, 20, 0)),
        C::block_span(720, 60, 60, false, false)
    );
    assert_eq!(
        C::span((8, 20, 0), (8, 20, 30)),
        C::block_span(750, 30, 0, false, true)
    );
    assert_eq!(
        C::span((8, 6, 30), (8, 7, 0)),
        C::block_span(0, 30, 0, true, false)
    );
    assert_eq!(
        C::span((8, 21, 0), (8, 21, 30)),
        C::block_span(750, 30, 0, false, true)
    );
}
