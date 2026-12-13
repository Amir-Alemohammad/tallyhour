mod support;

use chrono::NaiveDate;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal_macros::dec;
use std::collections::BTreeMap;
use support::ym;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::{Period, YearMonth};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn req(overrides: &[(i32, u32, u32)]) -> RequiredHours {
    RequiredHours::new(
        145,
        overrides
            .iter()
            .map(|&(y, m, h)| (YearMonth { year: y, month: m }, h))
            .collect(),
    )
}

#[test]
fn full_month_gives_exact_required_hours() {
    let nov = Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(req(&[]).period_minutes(&nov), dec!(8700));
}

#[test]
fn override_replaces_default_for_that_month_only() {
    let r = req(&[(2026, 12, 120)]);
    let nov_dec = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    assert_eq!(
        r.month_hours(YearMonth {
            year: 2026,
            month: 12
        }),
        120
    );
    assert_eq!(r.period_minutes(&nov_dec), dec!(15900)); // 145h + 120h
}

#[test]
fn partial_month_is_weekday_share() {
    let week = Period::new(d(2026, 11, 2), d(2026, 11, 6)).unwrap(); // 5 of 21 weekdays
    let got = req(&[]).period_minutes(&week);
    assert_eq!(
        got.round_dp(4),
        (dec!(8700) * dec!(5) / dec!(21)).round_dp(4)
    );
    assert_eq!(DurationFormat::hm(got.round().to_i64().unwrap()), "34:31");
}

#[test]
fn weekend_only_period_and_zero_override_give_zero() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    assert_eq!(req(&[]).period_minutes(&weekend), dec!(0));
    let aug = Period::new(d(2026, 8, 1), d(2026, 8, 31)).unwrap();
    assert_eq!(req(&[(2026, 8, 0)]).period_minutes(&aug), dec!(0));
    assert_eq!(req(&[]).day_target_minutes(d(2026, 11, 7)), dec!(0));
}

#[test]
fn has_override_is_true_for_set_months_even_at_the_default() {
    let r = RequiredHours::new(
        145,
        BTreeMap::from([(ym(2026, 11), 145), (ym(2026, 12), 0)]),
    );
    assert!(r.has_override(ym(2026, 11)));
    assert!(r.has_override(ym(2026, 12)));
    assert!(!r.has_override(ym(2026, 10)));
}
