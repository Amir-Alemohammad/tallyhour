mod support;

use chrono::NaiveTime;
use support::{d, entry, projects, running, tags, utc};
use tallyhour_core::period_range::PeriodRange;
use tallyhour_core::report::rows::ReportRows;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::report::ReportRow;
use tallyhour_core::types::report::{BillableFilter, ProjectFilter, ReportFilter, TagFilter};
use tallyhour_core::types::{Period, Rounding};
use tallyhour_core::zone::FixedOffsetZone;

fn build_in(
    entries: &[TimeEntry],
    filter: ReportFilter,
    rounding: Rounding,
    offset_minutes: i32,
) -> Vec<ReportRow> {
    let period = Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap();
    ReportRows::build(
        entries,
        &projects(),
        &tags(),
        &period,
        &filter,
        rounding,
        &FixedOffsetZone::new(offset_minutes),
    )
}

#[test]
fn excludes_running_entries_and_entries_outside_period() {
    let entries = vec![
        entry(1, Some(1), &[1], true, utc(2026, 11, 3, 9, 0), 90),
        entry(2, Some(1), &[], true, utc(2026, 10, 31, 9, 0), 60),
        running(3, Some(1), utc(2026, 11, 4, 9, 0)),
    ];
    let rows = build_in(&entries, ReportFilter::default(), Rounding::Off, 0);
    assert_eq!(
        rows.iter().map(|r| r.entry_id.0).collect::<Vec<_>>(),
        vec![1]
    );
}

#[test]
fn local_date_decides_the_day() {
    // 22:00 UTC on Oct 31 is 01:30 Nov 1 at UTC+03:30, so it is inside November
    let entries = vec![entry(1, Some(1), &[], true, utc(2026, 10, 31, 22, 0), 60)];
    let rows = build_in(&entries, ReportFilter::default(), Rounding::Off, 210);
    assert_eq!(rows[0].date, d(2026, 11, 1));
    assert_eq!(rows[0].start, NaiveTime::from_hms_opt(1, 30, 0).unwrap());
    assert_eq!(rows[0].end, NaiveTime::from_hms_opt(2, 30, 0).unwrap());
}

#[test]
fn filters_by_project_tag_and_billable() {
    let entries = vec![
        entry(1, Some(1), &[1], true, utc(2026, 11, 3, 9, 0), 60),
        entry(2, Some(2), &[2], false, utc(2026, 11, 3, 11, 0), 30),
        entry(3, None, &[], false, utc(2026, 11, 3, 12, 0), 15),
    ];
    let only = |f: ReportFilter| {
        build_in(&entries, f, Rounding::Off, 0)
            .iter()
            .map(|r| r.entry_id.0)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        only(ReportFilter {
            project: ProjectFilter::Only(ProjectId(2)),
            ..Default::default()
        }),
        vec![2]
    );
    assert_eq!(
        only(ReportFilter {
            tag: TagFilter::Only(TagId(1)),
            ..Default::default()
        }),
        vec![1]
    );
    assert_eq!(
        only(ReportFilter {
            billable: BillableFilter::No,
            ..Default::default()
        }),
        vec![3, 2]
    );
    assert_eq!(
        only(ReportFilter {
            billable: BillableFilter::Yes,
            ..Default::default()
        }),
        vec![1]
    );
}

#[test]
fn applies_rounding_and_names_missing_project() {
    let entries = vec![entry(1, None, &[], false, utc(2026, 11, 3, 9, 0), 52)];
    let rows = build_in(&entries, ReportFilter::default(), Rounding::Min15, 0);
    assert_eq!(rows[0].minutes, 45);
    assert_eq!(rows[0].project_name, "No project");
    assert_eq!(rows[0].project_color, "#8A949B");
}

#[test]
fn resolves_project_and_tag_names() {
    let entries = vec![entry(1, Some(1), &[1, 2], true, utc(2026, 11, 3, 9, 0), 60)];
    let rows = build_in(&entries, ReportFilter::default(), Rounding::Off, 0);
    assert_eq!(rows[0].project_name, "Platform API");
    assert_eq!(rows[0].project_color, "#4C8DFF");
    assert_eq!(rows[0].tag_names, vec!["backend", "team"]);
}

#[test]
fn sorts_newest_first_with_id_tie_break() {
    let entries = vec![
        entry(1, None, &[], true, utc(2026, 11, 3, 9, 0), 10),
        entry(2, None, &[], true, utc(2026, 11, 3, 9, 0), 10),
        entry(3, None, &[], true, utc(2026, 11, 4, 8, 0), 10),
        entry(4, None, &[], true, utc(2026, 11, 3, 14, 0), 10),
    ];
    let rows = build_in(&entries, ReportFilter::default(), Rounding::Off, 0);
    assert_eq!(
        rows.iter().map(|r| r.entry_id.0).collect::<Vec<_>>(),
        vec![3, 4, 2, 1]
    );
}

#[test]
fn utc_bounds_cover_entries_on_local_period_dates() {
    let (from, to) = PeriodRange::utc_bounds(&support::nov());
    assert_eq!(from, utc(2026, 10, 31, 0, 0));
    assert_eq!(to, utc(2026, 12, 2, 0, 0));
    // Nov 1 01:00 at UTC+03:30 is Oct 31 21:30 UTC.
    let early = utc(2026, 10, 31, 21, 30);
    // Nov 30 23:00 at UTC-10:00 is Dec 1 09:00 UTC.
    let late = utc(2026, 12, 1, 9, 0);
    for start in [early, late] {
        assert!(from <= start && start < to);
    }
    let fetched: Vec<TimeEntry> = [entry(1, Some(1), &[], true, early, 60)]
        .into_iter()
        .filter(|e| from <= e.start_utc_ms && e.start_utc_ms < to)
        .collect();
    let rows = build_in(&fetched, ReportFilter::default(), Rounding::Off, 210);
    assert_eq!(rows[0].date, d(2026, 11, 1));
}
