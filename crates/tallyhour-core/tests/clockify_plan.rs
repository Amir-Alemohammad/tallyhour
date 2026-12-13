mod support;

use std::collections::HashSet;

use support::{archived, d, tag, utc, ClockifyFixture, TestZone};
use tallyhour_core::clockify::ImportPlanner;
use tallyhour_core::types::clockify::{ClockStyle, DateOrder, SkipReason, SkippedRow};
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::import_plan::{CatalogRef, ImportCatalog, ImportKey};
use tallyhour_core::zone::FixedOffsetZone;
use DateOrder::MonthFirst;

#[test]
fn reads_rows_in_the_local_zone_across_midnight() {
    let read = ClockifyFixture::rows(ClockifyFixture::US, MonthFirst, &FixedOffsetZone::utc());
    assert_eq!(read.row_count, 3);
    assert_eq!(
        read.skipped,
        vec![SkippedRow {
            line: 5,
            reason: SkipReason::EndNotAfterStart
        }]
    );
    assert_eq!(
        (read.rows[0].start_utc_ms, read.rows[0].end_utc_ms),
        (utc(2026, 11, 3, 9, 30), utc(2026, 11, 3, 12, 0))
    );
    assert_eq!(
        (
            read.rows[0].project.as_deref(),
            read.rows[0].tags.clone(),
            read.rows[0].billable
        ),
        (
            Some("Platform API"),
            vec!["backend".to_string(), "api".to_string()],
            true
        )
    );
    assert_eq!(
        (read.rows[1].start_utc_ms, read.rows[1].end_utc_ms),
        (utc(2026, 11, 13, 23, 45), utc(2026, 11, 14, 0, 15))
    );
    assert_eq!(
        (
            read.rows[1].project.clone(),
            read.rows[1].billable,
            read.clock
        ),
        (None, false, ClockStyle::H12)
    );
    assert_eq!(
        read.utc_range(),
        Some((utc(2026, 11, 3, 9, 30), utc(2026, 11, 13, 23, 45) + 1))
    );
    let tehran = ClockifyFixture::rows(ClockifyFixture::US, MonthFirst, &FixedOffsetZone::new(210)); // UTC+3:30
    assert_eq!(tehran.rows[0].start_utc_ms, utc(2026, 11, 3, 6, 0));
}

#[test]
fn skips_bad_rows_with_a_reason() {
    let read = ClockifyFixture::rows(
        ClockifyFixture::SKIP_REASONS,
        MonthFirst,
        &FixedOffsetZone::utc(),
    );
    let reasons: Vec<_> = read.skipped.iter().map(|s| (s.line, s.reason)).collect();
    assert_eq!(
        reasons,
        vec![
            (2, SkipReason::BadDate),
            (3, SkipReason::BadTime),
            (4, SkipReason::NoEnd),
            (5, SkipReason::BadBillable),
            (6, SkipReason::EndNotAfterStart)
        ]
    );
    assert_eq!(
        (read.rows.len(), read.row_count, read.utc_range()),
        (0, 5, None)
    );
}

#[test]
fn a_row_with_two_faults_reports_the_first_check() {
    let read = ClockifyFixture::rows(ClockifyFixture::SKIP_ORDER, MonthFirst, &TestZone::gap());
    let reasons: Vec<_> = read.skipped.iter().map(|s| (s.line, s.reason)).collect();
    assert_eq!(
        reasons,
        vec![
            (2, SkipReason::NoEnd),
            (3, SkipReason::BadDate),
            (4, SkipReason::SkippedLocalTime)
        ]
    );
}

#[test]
fn a_time_skipped_by_dst_is_reported() {
    let read = ClockifyFixture::rows(ClockifyFixture::DST_GAP, MonthFirst, &TestZone::gap());
    assert_eq!(
        read.skipped,
        vec![
            SkippedRow {
                line: 2,
                reason: SkipReason::SkippedLocalTime
            },
            SkippedRow {
                line: 3,
                reason: SkipReason::SkippedLocalTime
            }
        ]
    );
    assert!(read.rows.is_empty());
}

#[test]
fn a_row_with_one_end_in_a_repeated_hour_is_skipped() {
    let read = ClockifyFixture::rows(ClockifyFixture::DST_FOLD, MonthFirst, &TestZone::fold());
    let reasons: Vec<_> = read.skipped.iter().map(|s| (s.line, s.reason)).collect();
    assert_eq!(
        reasons,
        vec![
            (2, SkipReason::AmbiguousLocalTime),
            (3, SkipReason::AmbiguousLocalTime),
            (5, SkipReason::AmbiguousLocalTime)
        ]
    );
}

#[test]
fn a_row_with_both_ends_in_a_repeated_hour_keeps_its_duration() {
    let read = ClockifyFixture::rows(ClockifyFixture::DST_FOLD, MonthFirst, &TestZone::fold());
    assert_eq!(read.rows.len(), 1);
    assert_eq!(
        (
            read.rows[0].line,
            read.rows[0].start_utc_ms,
            read.rows[0].end_utc_ms
        ),
        (4, utc(2026, 10, 25, 0, 10), utc(2026, 10, 25, 0, 50))
    );
}

#[test]
fn plans_matches_and_drops_duplicates() {
    let existing = HashSet::from([ImportKey {
        start_utc_ms: utc(2026, 11, 5, 9, 0),
        end_utc_ms: utc(2026, 11, 5, 10, 0),
        description: "Old".into(),
    }]);
    let (projects, tags) = (vec![archived(1, "Platform API")], vec![tag(4, "backend")]);
    let plan = ImportPlanner::plan(
        ClockifyFixture::rows(
            ClockifyFixture::PLAN_ROWS,
            MonthFirst,
            &FixedOffsetZone::utc(),
        ),
        ImportCatalog {
            projects: &projects,
            tags: &tags,
        },
        &existing,
    );
    assert_eq!(
        (
            plan.new_projects.clone(),
            plan.new_tags.clone(),
            plan.duplicates,
            plan.row_count
        ),
        (vec!["Ops".to_string()], vec!["api".to_string()], 2, 5)
    );
    assert_eq!(plan.entries.len(), 3);
    assert_eq!(
        (plan.entries[0].project, plan.entries[0].tags.clone()),
        (
            Some(CatalogRef::Existing(ProjectId(1))),
            vec![CatalogRef::Existing(TagId(4))]
        )
    );
    assert_eq!(
        (plan.entries[2].project, plan.entries[2].tags.clone()),
        (Some(CatalogRef::New(0)), vec![CatalogRef::New(0)])
    );
    assert_eq!(
        (plan.first_date, plan.last_date),
        (Some(d(2026, 11, 2)), Some(d(2026, 11, 4)))
    );
}

#[test]
fn takes_no_new_names_from_duplicate_or_skipped_rows() {
    let existing = HashSet::from([
        ImportKey {
            start_utc_ms: utc(2026, 11, 3, 9, 30),
            end_utc_ms: utc(2026, 11, 3, 12, 0),
            description: "Rate limiter, phase 1".into(),
        },
        ImportKey {
            start_utc_ms: utc(2026, 11, 13, 23, 45),
            end_utc_ms: utc(2026, 11, 14, 0, 15),
            description: "Said \"hi\"\nto the team".into(),
        },
    ]);
    let plan = ImportPlanner::plan(
        ClockifyFixture::rows(ClockifyFixture::US, MonthFirst, &FixedOffsetZone::utc()),
        ImportCatalog {
            projects: &[],
            tags: &[],
        },
        &existing,
    );
    assert_eq!(
        (plan.entries.len(), plan.duplicates, plan.skipped.len()),
        (0, 2, 1)
    );
    assert_eq!(
        (
            plan.new_projects,
            plan.new_tags,
            plan.first_date,
            plan.last_date
        ),
        (vec![], vec![], None, None)
    );
}
