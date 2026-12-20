mod support;

use support::zone_fixture::ZoneFixture;
use support::{filter_input, monthly, only_project, query, utc, ReportStore};
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::report::{BillableFilter, ProjectFilter, TagFilter};
use tallyhour_core::types::{Rounding, Settings};
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::ReportQueryParser;
use tallyhour_lib::types::{BillableChoice, ReportQuery};

#[test]
fn november_matches_the_spec_example() {
    let store = ReportStore::new(&monthly());
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 9045);
    let v = store
        .service()
        .report(&query("2026-11-01", "2026-11-30"))
        .unwrap();
    assert_eq!(
        (v.period.label.as_str(), v.entry_count, v.empty),
        ("Nov 1 – Nov 30, 2026", 1, false)
    );
    assert_eq!(
        (v.kpis.salary.amount.as_str(), v.hourly_rate.as_str()),
        ("2,703.10", "$17.93")
    );
    assert_eq!(
        (v.total_hours.as_str(), v.total_value.as_str()),
        ("150:45", "$2,703.10")
    );
    assert_eq!(
        (v.groups[0].name.as_str(), v.groups[0].share.as_str()),
        ("No project", "100.0%")
    );
    assert_eq!(v.kpis.required_note.text, "145h · default");
}

#[test]
fn filters_recalculate_worked_against_full_required() {
    let store = ReportStore::new(&monthly());
    let platform = store.project("Platform API");
    store.entry("a", Some(platform), &[], utc(2026, 11, 2, 8, 0), 120);
    store.entry("b", None, &[], utc(2026, 11, 3, 8, 0), 60);
    let request = ReportQuery {
        filter: only_project(platform),
        ..query("2026-11-01", "2026-11-30")
    };
    let v = store.service().report(&request).unwrap();
    assert_eq!(
        (v.kpis.worked.hours.as_str(), v.kpis.required.hours.as_str()),
        ("2", "145")
    );
    assert_eq!(v.kpis.difference_label, "Missing hours");
    assert_eq!(v.options.all_hours, "3:00");
}

#[test]
fn detail_pages_newest_first_with_rounded_durations() {
    let store = ReportStore::new(&Settings {
        rounding: Rounding::Min15,
        ..monthly()
    });
    let (team, backend) = (store.tag("team"), store.tag("backend"));
    store.entry(
        "deploy",
        None,
        &[team, backend],
        utc(2026, 11, 2, 8, 0),
        473,
    );
    store.entry("review", None, &[], utc(2026, 11, 3, 8, 0), 60);
    store.entry("", None, &[], utc(2026, 11, 4, 8, 0), 60);
    let service = store.service();
    let v = service
        .report(&ReportQuery {
            detail_limit: 2,
            ..query("2026-11-01", "2026-11-30")
        })
        .unwrap();
    let detail = &v.detail;
    assert_eq!(
        (
            detail.rows.len(),
            detail.total_count,
            detail.has_more,
            detail.count_label.as_str()
        ),
        (2, 3, true, "3 entries")
    );
    let newest = &detail.rows[0];
    assert_eq!(
        (
            newest.date.as_str(),
            newest.description.as_str(),
            newest.description_muted
        ),
        ("Nov 4", "(no description)", true)
    );
    assert_eq!(detail.rows[1].date, "Nov 3");
    let full = service.report(&query("2026-11-01", "2026-11-30")).unwrap();
    let nov2 = &full.detail.rows[2];
    assert_eq!(
        (
            nov2.duration.as_str(),
            nov2.entry.duration_label.as_str(),
            nov2.tags.as_str()
        ),
        ("8:00", "7:53:00", "backend, team")
    );
}

#[test]
fn a_limit_of_zero_still_shows_one_row() {
    let store = ReportStore::new(&monthly());
    store.entry("a", None, &[], utc(2026, 11, 2, 8, 0), 60);
    store.entry("b", None, &[], utc(2026, 11, 3, 8, 0), 60);
    let v = store
        .service()
        .report(&ReportQuery {
            detail_limit: 0,
            ..query("2026-11-01", "2026-11-30")
        })
        .unwrap();
    assert_eq!((v.detail.rows.len(), v.detail.has_more), (1, true));
}

#[test]
fn options_show_period_hours_and_keep_the_active_filter() {
    let store = ReportStore::new(&monthly());
    store.project("Idle");
    let old = store.project("Old");
    let platform = store.project("Platform API");
    let backend = store.tag("backend");
    store.tag("team");
    store.entry("o", Some(old), &[], utc(2026, 10, 5, 8, 0), 60);
    store.archive(old);
    store.entry("p", Some(platform), &[backend], utc(2026, 11, 2, 8, 0), 120);
    let service = store.service();
    let v = service.report(&query("2026-11-01", "2026-11-30")).unwrap();
    let names: Vec<(&str, &str)> = v
        .options
        .projects
        .iter()
        .map(|o| (o.name.as_str(), o.hours.as_str()))
        .collect();
    assert_eq!(names, [("Idle", ""), ("Platform API", "2:00")]);
    assert_eq!(
        v.options
            .tags
            .iter()
            .map(|o| (o.name.as_str(), o.hours.as_str()))
            .collect::<Vec<_>>(),
        [("backend", "2:00"), ("team", "")]
    );
    let filtered = service
        .report(&ReportQuery {
            filter: only_project(old),
            ..query("2026-11-01", "2026-11-30")
        })
        .unwrap();
    assert!(filtered.options.projects.iter().any(|o| o.name == "Old"));
    assert!(filtered.empty);
}

#[test]
fn local_dates_decide_the_period() {
    let store = ReportStore::new(&monthly());
    store.entry("in", None, &[], utc(2026, 10, 31, 21, 0), 60);
    store.entry("out", None, &[], utc(2026, 11, 30, 21, 0), 60);
    let v = store
        .service()
        .report(&query("2026-11-01", "2026-11-30"))
        .unwrap();
    assert_eq!((v.entry_count, v.total_hours.as_str()), (1, "1:00"));
    assert_ne!(v.chart.bars[0].height_percent, "0.0");
}

#[test]
fn a_year_is_monthly_in_the_chart_and_weekly_by_week() {
    let store = ReportStore::new(&monthly());
    let v = store
        .service()
        .report(&query("2026-01-01", "2026-12-31"))
        .unwrap();
    assert_eq!(
        (
            v.chart.title.as_str(),
            v.chart.bars.len(),
            v.weekly.columns.len()
        ),
        ("Hours per month", 12, 53)
    );
}

#[test]
fn a_bad_period_is_invalid_input() {
    let store = ReportStore::new(&monthly());
    assert_eq!(
        store
            .service()
            .report(&query("2026-11-30", "2026-11-01"))
            .unwrap_err(),
        AppError::InvalidInput("Pick a valid period".into())
    );
}

#[test]
fn filter_input_maps_project_tag_and_billable_choices() {
    let yes = ReportQueryParser::filter(&filter_input(Some(7), Some(9), BillableChoice::Yes));
    assert_eq!(yes.project, ProjectFilter::Only(ProjectId(7)));
    assert_eq!(yes.tag, TagFilter::Only(TagId(9)));
    assert_eq!(yes.billable, BillableFilter::Yes);
    let no = ReportQueryParser::filter(&filter_input(None, None, BillableChoice::No));
    assert_eq!((no.project, no.tag), (ProjectFilter::Any, TagFilter::Any));
    assert_eq!(no.billable, BillableFilter::No);
    let any = ReportQueryParser::filter(&filter_input(None, None, BillableChoice::Any));
    assert_eq!(any.billable, BillableFilter::Any);
}

#[test]
fn report_uses_live_zone() {
    let store = ReportStore::new(&monthly());
    store.entry("late", None, &[], utc(2026, 11, 30, 22, 45), 60);
    let zone = ZoneFixture::live(Some("Asia/Tehran"));
    let service = store.service_in(&zone);
    let december = service.report(&query("2026-12-01", "2026-12-31")).unwrap();
    let november = service.report(&query("2026-11-01", "2026-11-30")).unwrap();
    assert_eq!((december.entry_count, november.entry_count), (1, 0));
}
