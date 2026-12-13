mod support;

use support::CalendarSupport as C;
use tallyhour_lib::types::LiveGrowth;
use tallyhour_lib::views::{CalendarWindow, ColumnLayout};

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
        C::block_span(0, 30, -30, true, false)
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
        C::block_span(0, 30, -270, true, false)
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
fn growth_of_a_block_still_above_the_window_is_negative() {
    // running since 06:00, now 06:30: the window has not opened yet
    let s = C::span((8, 6, 0), (8, 6, 30));
    assert_eq!(s.height, 30);
    assert_eq!(
        CalendarWindow::growth(&s),
        LiveGrowth {
            visible_minutes: -30,
            limit_minutes: 780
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

#[test]
fn touching_blocks_share_one_column() {
    assert_eq!(
        ColumnLayout::assign(&[(0, 60), (60, 120)]),
        vec![C::cs(0, 1), C::cs(0, 1)]
    );
}

#[test]
fn a_chain_of_overlaps_is_one_cluster() {
    assert_eq!(
        ColumnLayout::assign(&[(0, 120), (30, 90), (60, 180)]),
        vec![C::cs(0, 3), C::cs(1, 3), C::cs(2, 3)]
    );
    assert_eq!(
        ColumnLayout::assign(&[(0, 120), (30, 60), (90, 150)]),
        vec![C::cs(0, 2), C::cs(1, 2), C::cs(1, 2)]
    );
}

#[test]
fn separate_clusters_keep_their_own_width() {
    assert_eq!(
        ColumnLayout::assign(&[(0, 60), (30, 90), (200, 260)]),
        vec![C::cs(0, 2), C::cs(1, 2), C::cs(0, 1)]
    );
    assert_eq!(
        ColumnLayout::assign(&[(0, 300), (400, 460), (430, 490)]),
        vec![C::cs(0, 1), C::cs(0, 2), C::cs(1, 2)]
    );
}

#[test]
fn input_order_and_ties() {
    assert_eq!(
        ColumnLayout::assign(&[(0, 60), (0, 60)]),
        vec![C::cs(0, 2), C::cs(1, 2)]
    );
    // the taller block of two with the same top goes first
    assert_eq!(
        ColumnLayout::assign(&[(0, 30), (0, 90)]),
        vec![C::cs(1, 2), C::cs(0, 2)]
    );
    assert_eq!(
        ColumnLayout::assign(&[(200, 260), (0, 60)]),
        vec![C::cs(0, 1), C::cs(0, 1)]
    );
    assert!(ColumnLayout::assign(&[]).is_empty());
}
