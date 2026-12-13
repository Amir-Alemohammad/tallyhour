mod support;

use support::{d, period_input};
use tallyhour_core::types::PresetKind;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{PeriodService, ReportQueryParser};

#[test]
fn presets_resolve_against_today_in_picker_order() {
    let presets = PeriodService::presets(d(2026, 12, 13));
    let labels: Vec<&str> = presets.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Today",
            "Yesterday",
            "This week",
            "Last week",
            "This month",
            "Last month",
            "Last 30 days",
            "This year",
            "Last year"
        ]
    );
    let last_month = &presets[5];
    assert_eq!(last_month.kind, PresetKind::LastMonth);
    assert_eq!(
        (
            last_month.period.start.as_str(),
            last_month.period.end.as_str()
        ),
        ("2026-11-01", "2026-11-30")
    );
    assert_eq!(last_month.period.label, "Nov 1 – Nov 30, 2026");
    assert_eq!(
        (
            presets[2].period.start.as_str(),
            presets[2].period.end.as_str()
        ),
        ("2026-12-07", "2026-12-13")
    );
    assert_eq!(presets[6].period.start, "2026-11-14");
}

#[test]
fn shift_moves_months_by_months_and_days_by_length() {
    let nov = period_input("2026-11-01", "2026-11-30");
    assert_eq!(
        PeriodService::shift(&nov, -1).unwrap().label,
        "Oct 1 – Oct 31, 2026"
    );
    let week = PeriodService::shift(&period_input("2026-12-07", "2026-12-13"), 1).unwrap();
    assert_eq!(
        (week.start.as_str(), week.end.as_str()),
        ("2026-12-14", "2026-12-20")
    );
    let two = PeriodService::shift(&period_input("2026-10-01", "2026-11-30"), 5).unwrap();
    assert_eq!(two.label, "Dec 1, 2026 – Jan 31, 2027");
}

#[test]
fn shift_by_zero_keeps_the_period() {
    let same = PeriodService::shift(&period_input("2026-11-01", "2026-11-30"), 0).unwrap();
    assert_eq!(same.label, "Nov 1 – Nov 30, 2026");
}

#[test]
fn bad_periods_are_refused_with_user_copy() {
    for (start, end) in [
        ("2026-11-30", "2026-11-01"),
        ("2026-1-1", "2026-01-31"),
        ("", "2026-01-31"),
    ] {
        assert_eq!(
            ReportQueryParser::period(&period_input(start, end)).unwrap_err(),
            AppError::InvalidInput("Pick a valid period".into())
        );
    }
}
