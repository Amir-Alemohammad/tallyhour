mod support;

use chrono::NaiveDate;
use support::ym;
use tallyhour_core::period::PeriodPresets;
use tallyhour_core::types::period::PresetKind;
use tallyhour_core::types::Period;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn per(start: NaiveDate, end: NaiveDate) -> Period {
    Period::new(start, end).unwrap()
}

#[test]
fn resolves_presets() {
    let t = d(2026, 12, 13);
    assert_eq!(
        PeriodPresets::resolve(PresetKind::ThisWeek, t),
        per(d(2026, 12, 7), d(2026, 12, 13))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::LastWeek, t),
        per(d(2026, 11, 30), d(2026, 12, 6))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::LastMonth, t),
        per(d(2026, 11, 1), d(2026, 11, 30))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::Last30Days, t),
        per(d(2026, 11, 14), d(2026, 12, 13))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::Yesterday, t),
        per(d(2026, 12, 12), d(2026, 12, 12))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::LastYear, t),
        per(d(2025, 1, 1), d(2025, 12, 31))
    );
}

#[test]
fn resolves_remaining_presets_and_lists_all() {
    let t = d(2026, 12, 13);
    assert_eq!(PeriodPresets::resolve(PresetKind::Today, t), per(t, t));
    assert_eq!(
        PeriodPresets::resolve(PresetKind::ThisMonth, t),
        per(d(2026, 12, 1), d(2026, 12, 31))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::ThisYear, t),
        per(d(2026, 1, 1), d(2026, 12, 31))
    );
    assert_eq!(
        PeriodPresets::resolve(PresetKind::LastMonth, d(2026, 1, 5)),
        per(d(2025, 12, 1), d(2025, 12, 31))
    );
    assert_eq!(PeriodPresets::all().len(), 9);
    assert_eq!(PeriodPresets::all()[0], PresetKind::Today);
    assert_eq!(PeriodPresets::all()[8], PresetKind::LastYear);
}

#[test]
fn shifts_whole_months_by_month_count_and_others_by_length() {
    assert_eq!(
        per(d(2026, 11, 1), d(2026, 11, 30)).shift(1),
        per(d(2026, 12, 1), d(2026, 12, 31))
    );
    assert_eq!(
        per(d(2026, 11, 1), d(2026, 12, 31)).shift(-1),
        per(d(2026, 9, 1), d(2026, 10, 31))
    );
    assert_eq!(
        per(d(2026, 1, 1), d(2026, 1, 31)).shift(1),
        per(d(2026, 2, 1), d(2026, 2, 28))
    );
    assert_eq!(
        per(d(2026, 11, 3), d(2026, 11, 9)).shift(1),
        per(d(2026, 11, 10), d(2026, 11, 16))
    );
}

#[test]
fn labels() {
    assert_eq!(
        per(d(2026, 12, 13), d(2026, 12, 13)).label(),
        "Dec 13, 2026"
    );
    assert_eq!(
        per(d(2026, 11, 1), d(2026, 11, 30)).label(),
        "Nov 1 – Nov 30, 2026"
    );
    assert_eq!(
        per(d(2026, 12, 1), d(2027, 1, 31)).label(),
        "Dec 1, 2026 – Jan 31, 2027"
    );
}

#[test]
fn single_month_only_for_one_whole_month() {
    assert_eq!(
        per(d(2026, 11, 1), d(2026, 11, 30)).single_month(),
        Some(ym(2026, 11))
    );
    assert_eq!(per(d(2026, 11, 2), d(2026, 11, 30)).single_month(), None);
    assert_eq!(per(d(2026, 10, 1), d(2026, 11, 30)).single_month(), None);
    assert_eq!(
        per(d(2026, 2, 1), d(2026, 2, 28)).single_month(),
        Some(ym(2026, 2))
    );
}
