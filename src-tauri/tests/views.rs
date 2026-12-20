mod support;

use support::{d, entry, projects, tags, utc};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::types::EntryFields;
use tallyhour_lib::views::{CatalogLookup, EntryViewMapper, RecentEntriesBuilder};

#[test]
fn maps_labels_in_local_zone() {
    let zone = FixedOffsetZone::new(210);
    let lookup = CatalogLookup::new(projects(), tags());
    let v = EntryViewMapper::new(&lookup, &zone).map(&entry(
        1,
        utc(2026, 12, 11, 5, 30),
        Some(utc(2026, 12, 11, 7, 30)),
        Some(1),
        &[2, 1],
    ));
    assert_eq!(
        (v.date.as_str(), v.from.as_str(), v.to.as_deref()),
        ("2026-12-11", "09:00", Some("11:00"))
    );
    assert_eq!(
        (v.range_label.as_str(), v.duration_label.as_str(), v.minutes),
        ("09:00 – 11:00", "2:00:00", Some(120))
    );
    assert_eq!(
        (v.project_name.as_str(), v.project_color.as_str()),
        ("Platform API", "#4C8DFF")
    );
    assert_eq!(v.tag_names, vec!["backend", "team"]);
}

#[test]
fn entry_without_project_uses_no_project_label_and_running_has_no_end_labels() {
    let zone = FixedOffsetZone::new(0);
    let lookup = CatalogLookup::new(projects(), tags());
    let v = EntryViewMapper::new(&lookup, &zone).map(&entry(
        2,
        utc(2026, 12, 11, 9, 0),
        None,
        None,
        &[],
    ));
    assert_eq!(
        (v.project_name.as_str(), v.project_color.as_str()),
        ("No project", "#8A949B")
    );
    assert_eq!((v.date.as_str(), v.from.as_str()), ("2026-12-11", "09:00"));
    assert_eq!(
        (
            v.to,
            v.minutes,
            v.range_label.as_str(),
            v.duration_label.as_str()
        ),
        (None, None, "", "")
    );
}

#[test]
fn groups_by_local_start_date_newest_first() {
    let zone = FixedOffsetZone::new(210);
    let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    // Supplied oldest-first so the within-day sort is what puts entry 1 first.
    let entries = vec![
        entry(
            2,
            utc(2026, 12, 10, 21, 0),
            Some(utc(2026, 12, 10, 22, 0)),
            None,
            &[],
        ), // 00:30 local on Dec 11
        entry(
            1,
            utc(2026, 12, 11, 6, 0),
            Some(utc(2026, 12, 11, 7, 0)),
            None,
            &[],
        ),
        entry(
            3,
            utc(2026, 12, 9, 20, 0),
            Some(utc(2026, 12, 9, 21, 15)),
            None,
            &[],
        ), // 23:30 local Dec 9, ends after midnight
        entry(4, utc(2026, 12, 11, 8, 0), None, None, &[]), // running: excluded
    ];
    let r = RecentEntriesBuilder::build(&entries, &mapper, &zone, d(2026, 12, 11), 14, false);
    let labels: Vec<_> = r.days.iter().map(|g| g.label.as_str()).collect();
    assert_eq!(labels, vec!["Today · Fri, Dec 11", "Wed, Dec 9"]);
    assert_eq!(
        r.days[0].entries.iter().map(|e| e.id).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(
        (r.days[0].total_minutes, r.days[0].total_label.as_str()),
        (120, "2:00:00")
    );
    assert_eq!(r.days[1].total_label, "1:15:00");
}

#[test]
fn window_keeps_exactly_day_count_days() {
    let zone = FixedOffsetZone::new(0);
    let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    let inside = entry(
        1,
        utc(2026, 11, 28, 9, 0),
        Some(utc(2026, 11, 28, 10, 0)),
        None,
        &[],
    ); // today - 13
    let outside = entry(
        2,
        utc(2026, 11, 27, 9, 0),
        Some(utc(2026, 11, 27, 10, 0)),
        None,
        &[],
    ); // today - 14
    let r = RecentEntriesBuilder::build(
        &[inside, outside],
        &mapper,
        &zone,
        d(2026, 12, 11),
        14,
        true,
    );
    assert_eq!(r.days.len(), 1);
    assert_eq!((r.day_count, r.has_more), (14, true));
}

#[test]
fn entry_dated_after_today_is_excluded() {
    let zone = FixedOffsetZone::new(0);
    let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    let future = entry(
        1,
        utc(2026, 12, 12, 9, 0),
        Some(utc(2026, 12, 12, 10, 0)),
        None,
        &[],
    );
    let r = RecentEntriesBuilder::build(&[future], &mapper, &zone, d(2026, 12, 11), 14, false);
    assert!(r.days.is_empty());
}

#[test]
fn draft_trims_the_description() {
    let fields = EntryFields {
        description: "  Spec review \n".to_string(),
        project_id: Some(1),
        tag_ids: vec![2],
        billable: true,
    };
    let draft = fields.draft(1000, Some(2000));
    assert_eq!(draft.description, "Spec review");
    assert_eq!((draft.start_utc_ms, draft.end_utc_ms), (1000, Some(2000)));
}

#[test]
fn labels_an_entry_and_a_day_total_with_seconds() {
    let zone = FixedOffsetZone::new(0);
    let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    let long = entry(
        1,
        utc(2026, 12, 11, 10, 27),
        Some(utc(2026, 12, 11, 14, 31) + 12_000),
        None,
        &[],
    );
    assert_eq!(mapper.map(&long).duration_label, "4:04:12");
    let second = entry(
        2,
        utc(2026, 12, 11, 15, 0),
        Some(utc(2026, 12, 11, 15, 0) + 50_000),
        None,
        &[],
    );
    let r =
        RecentEntriesBuilder::build(&[long, second], &mapper, &zone, d(2026, 12, 11), 14, false);
    assert_eq!(r.days[0].total_label, "4:05:02");
}
