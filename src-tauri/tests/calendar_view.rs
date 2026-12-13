mod support;

use support::{d, entry, utc, CalendarSupport as C, DstZone};
use tallyhour_lib::types::LiveGrowth;

#[test]
fn days_labels_and_week_frame() {
    let w = C::week(&[]);
    assert_eq!(
        (
            w.label.as_str(),
            w.days.len(),
            w.hours.len(),
            w.window_minutes,
            w.as_of_utc_ms
        ),
        ("Dec 7 – Dec 13, 2026", 7, 13, 780, utc(2026, 12, 9, 6, 42))
    );
    assert_eq!(
        (
            w.days[0].date.as_str(),
            w.days[0].label.as_str(),
            w.days[0].long_label.as_str()
        ),
        ("2026-12-07", "Mon 7", "Mon, Dec 7")
    );
    assert_eq!(
        w.days.iter().map(|d| d.today).collect::<Vec<_>>(),
        [false, false, true, false, false, false, false]
    );
    assert_eq!(w.days[6].total_label, "0:00");
}

#[test]
fn places_blocks_with_labels_colors_and_columns() {
    let mut blank = entry(
        6,
        utc(2026, 12, 10, 10, 30),
        Some(utc(2026, 12, 10, 11, 30)),
        Some(1),
        &[],
    );
    blank.description = "  ".into();
    let w = C::week(&[
        entry(
            1,
            utc(2026, 12, 8, 5, 30),
            Some(utc(2026, 12, 8, 7, 0)),
            Some(1),
            &[],
        ), // Tue 09:00-10:30
        entry(
            4,
            utc(2026, 12, 8, 6, 30),
            Some(utc(2026, 12, 8, 7, 30)),
            None,
            &[],
        ), // Tue 10:00-11:00
        blank, // Thu 14:00-15:00
    ]);
    let tue = &w.days[1];
    let first = &tue.blocks[0];
    assert_eq!(
        (
            first.label.as_str(),
            first.sub.as_str(),
            first.entry.project_color.as_str()
        ),
        ("entry 1", "09:00–10:30", "#4C8DFF")
    );
    assert_eq!(
        (first.top, first.height, first.column, first.columns),
        (120, 90, 0, 2)
    );
    assert_eq!(
        (
            tue.blocks[1].entry.project_color.as_str(),
            tue.blocks[1].column,
            tue.blocks[1].columns
        ),
        ("#8A949B", 1, 2)
    );
    assert_eq!(
        (tue.finished_minutes, tue.total_label.as_str()),
        (150, "2:30")
    );
    assert_eq!(w.days[3].blocks[0].label, "Platform API");
}

#[test]
fn local_start_date_decides_the_day_and_midnight_crossers_are_cut() {
    let w = C::week(&[
        entry(
            2,
            utc(2026, 12, 7, 19, 30),
            Some(utc(2026, 12, 7, 21, 30)),
            None,
            &[],
        ), // Mon 23:00 - Tue 01:00
        entry(
            3,
            utc(2026, 12, 6, 21, 0),
            Some(utc(2026, 12, 6, 21, 45)),
            None,
            &[],
        ), // Mon 00:30-01:15 local
        entry(
            7,
            utc(2026, 12, 13, 21, 0),
            Some(utc(2026, 12, 13, 22, 0)),
            None,
            &[],
        ), // next Monday: not this week
    ]);
    let mon = &w.days[0];
    assert_eq!(mon.blocks.len(), 2);
    assert_eq!(
        (
            mon.blocks[0].top,
            mon.blocks[0].height,
            mon.blocks[0].cut_top
        ),
        (0, 30, true)
    );
    assert_eq!(
        (
            mon.blocks[1].top,
            mon.blocks[1].cut_bottom,
            mon.blocks[1].sub.as_str()
        ),
        (750, true, "23:00–01:00")
    );
    assert_eq!(mon.total_label, "2:45");
    assert!(w.days[1].blocks.is_empty());
    assert_eq!(w.days.iter().map(|d| d.blocks.len()).sum::<usize>(), 2);
}

#[test]
fn the_running_entry_is_a_live_block_without_finished_minutes() {
    let w = C::week(&[entry(5, utc(2026, 12, 9, 5, 42), None, Some(1), &[])]); // Wed 09:12
    let block = &w.days[2].blocks[0];
    assert_eq!(
        (block.sub.as_str(), block.top, block.height),
        ("running · 09:12–now", 132, 60)
    );
    assert_eq!(
        block.live,
        Some(LiveGrowth {
            visible_minutes: 60,
            limit_minutes: 648
        })
    );
    assert_eq!(
        (w.days[2].finished_minutes, w.days[2].total_label.as_str()),
        (0, "0:00")
    );
}

#[test]
fn the_running_block_takes_part_in_the_overlap_layout() {
    let w = C::week(&[
        entry(
            1,
            utc(2026, 12, 9, 5, 30),
            Some(utc(2026, 12, 9, 7, 0)),
            None,
            &[],
        ), // Wed 09:00-10:30
        entry(5, utc(2026, 12, 9, 5, 42), None, None, &[]), // running from 09:12
    ]);
    assert_eq!(
        w.days[2]
            .blocks
            .iter()
            .map(|b| (b.column, b.columns))
            .collect::<Vec<_>>(),
        [(0, 2), (1, 2)]
    );
}

#[test]
fn dst_days_use_wall_clock_positions_and_real_totals() {
    // spring forward at 01:00 UTC on Sun Mar 29 2026, +60 -> +120; week Mar 23-29
    let spring = DstZone::new(utc(2026, 3, 29, 1, 0), 60, 120);
    let w = C::week_in(
        &spring,
        d(2026, 3, 23),
        &[
            entry(
                1,
                utc(2026, 3, 29, 0, 30),
                Some(utc(2026, 3, 29, 1, 30)),
                None,
                &[],
            ), // 01:30 -> 03:30 wall, 60 real
            entry(
                2,
                utc(2026, 3, 29, 6, 0),
                Some(utc(2026, 3, 29, 7, 0)),
                None,
                &[],
            ), // 08:00-09:00
        ],
    );
    let sun = &w.days[6];
    assert_eq!(
        (
            sun.blocks[0].top,
            sun.blocks[0].cut_top,
            sun.blocks[1].top,
            sun.blocks[1].height
        ),
        (0, true, 60, 60)
    );
    assert_eq!(sun.total_label, "2:00");
    // fall back at 01:00 UTC on Sun Oct 25 2026, +120 -> +60; 02:30 first pass to 02:15 second pass
    let fall = DstZone::new(utc(2026, 10, 25, 1, 0), 120, 60);
    let w = C::week_in(
        &fall,
        d(2026, 10, 19),
        &[entry(
            3,
            utc(2026, 10, 25, 0, 30),
            Some(utc(2026, 10, 25, 1, 15)),
            None,
            &[],
        )],
    );
    assert_eq!(
        (
            w.days[6].blocks[0].top,
            w.days[6].blocks[0].height,
            w.days[6].total_label.as_str()
        ),
        (0, 30, "0:45")
    );
}

#[test]
fn a_blank_description_without_a_project_gets_the_no_project_label() {
    let mut blank = entry(
        8,
        utc(2026, 12, 8, 5, 30),
        Some(utc(2026, 12, 8, 6, 30)),
        None,
        &[],
    );
    blank.description = "  ".into();
    let w = C::week(&[blank]);
    assert_eq!(w.days[1].blocks[0].label, "No project");
}

#[test]
fn a_running_entry_starting_after_now_is_a_minimum_block_that_is_live() {
    // Wed 12:00 local, while the clock reads 10:12
    let w = C::week(&[entry(9, utc(2026, 12, 9, 8, 30), None, None, &[])]);
    let block = &w.days[2].blocks[0];
    assert_eq!((block.top, block.height), (300, 30));
    assert_eq!(
        block.live,
        Some(LiveGrowth {
            visible_minutes: 0,
            limit_minutes: 480
        })
    );
}

#[test]
fn a_finished_block_is_not_live() {
    let w = C::week(&[entry(
        1,
        utc(2026, 12, 8, 5, 30),
        Some(utc(2026, 12, 8, 7, 0)),
        None,
        &[],
    )]);
    assert_eq!(w.days[1].blocks[0].live, None);
}
