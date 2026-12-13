use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use tallyhour_core::pay::PayCalculator;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::{Currency, Overtime, PayMode, Period, Settings, YearMonth};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn nov() -> Period {
    Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap()
}

fn req145() -> RequiredHours {
    RequiredHours::new(145, Default::default())
}

fn monthly(amount: Decimal, currency: Currency) -> Settings {
    Settings {
        pay_mode: PayMode::Monthly,
        currency,
        amount,
        ..Settings::default()
    }
}

fn hourly(amount: Decimal) -> Settings {
    Settings {
        pay_mode: PayMode::Hourly,
        currency: Currency::Usd,
        amount,
        ..Settings::default()
    }
}

#[test]
fn mockup_november_statement() {
    let p = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &req145(), &nov(), 9045);
    assert_eq!(p.required_minutes, dec!(8700));
    assert_eq!(p.difference_minutes, dec!(345));
    assert_eq!(p.overtime_minutes, dec!(345));
    assert_eq!(p.overtime_factor, dec!(1));
    assert_eq!(p.hourly_rate, dec!(17.93));
    assert_eq!(p.regular_pay, dec!(2600.00));
    assert_eq!(p.overtime_pay, dec!(103.10));
    assert_eq!(p.total, dec!(2703.10));
}

#[test]
fn overtime_multiplier_applies() {
    let mut s = monthly(dec!(2600), Currency::Usd);
    s.overtime = Overtime::X1_5;
    assert_eq!(
        PayCalculator::calculate(&s, &req145(), &nov(), 9045).total,
        dec!(2754.66)
    );
    s.overtime = Overtime::Unpaid;
    assert_eq!(
        PayCalculator::calculate(&s, &req145(), &nov(), 9045).total,
        dec!(2600.00)
    );
}

#[test]
fn missing_hours_deducted_only_when_enabled() {
    let mut s = monthly(dec!(2600), Currency::Usd);
    let short = PayCalculator::calculate(&s, &req145(), &nov(), 8100);
    assert_eq!(short.difference_minutes, dec!(-600));
    assert_eq!(short.overtime_minutes, dec!(0));
    assert_eq!(
        PayCalculator::calculate(&s, &req145(), &nov(), 8100).total,
        dec!(2420.69)
    );
    s.deduct_missing = false;
    assert_eq!(
        PayCalculator::calculate(&s, &req145(), &nov(), 8100).total,
        dec!(2600.00)
    );
}

#[test]
fn hourly_mode() {
    let mut s = hourly(dec!(20));
    s.overtime = Overtime::X1_25;
    let p = PayCalculator::calculate(&s, &req145(), &nov(), 9045);
    assert_eq!(p.regular_pay, dec!(2900.00));
    assert_eq!(p.overtime_pay, dec!(143.75));
    assert_eq!(p.total, dec!(3043.75));
}

#[test]
fn irt_matches_mockup() {
    let p = PayCalculator::calculate(
        &monthly(dec!(180000000), Currency::Irt),
        &req145(),
        &nov(),
        9045,
    );
    assert_eq!(p.hourly_rate, dec!(1241379));
    assert_eq!(p.total, dec!(187137931));
}

#[test]
fn two_months_with_override_are_settled_as_one_period() {
    let r = RequiredHours::new(
        145,
        [(
            YearMonth {
                year: 2026,
                month: 12,
            },
            120,
        )]
        .into(),
    );
    let p = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    let pay = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &r, &p, 16000);
    assert_eq!(pay.required_minutes, dec!(15900));
    assert_eq!(pay.hourly_rate, dec!(19.62));
    assert_eq!(pay.total, dec!(5232.70));
}

#[test]
fn weekend_only_period_pays_all_work_as_overtime() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    let p = PayCalculator::calculate(
        &monthly(dec!(2600), Currency::Usd),
        &req145(),
        &weekend,
        120,
    );
    assert_eq!(p.required_minutes, dec!(0));
    assert_eq!(p.regular_pay, dec!(0.00));
    assert_eq!(p.overtime_pay, dec!(35.86));
}

#[test]
fn zero_hour_month_without_deduction_still_pays_salary() {
    let r = RequiredHours::new(
        145,
        [(
            YearMonth {
                year: 2026,
                month: 8,
            },
            0,
        )]
        .into(),
    );
    let aug = Period::new(d(2026, 8, 1), d(2026, 8, 31)).unwrap();
    let mut s = monthly(dec!(2600), Currency::Usd);
    s.deduct_missing = false;
    assert_eq!(
        PayCalculator::calculate(&s, &r, &aug, 0).total,
        dec!(2600.00)
    );
}

#[test]
fn hourly_half_cent_rounds_up() {
    for (worked, total) in [
        (7010, dec!(1770.03)),
        (7022, dec!(1773.06)),
        (7034, dec!(1776.09)),
    ] {
        let p = PayCalculator::calculate(&hourly(dec!(15.15)), &req145(), &nov(), worked);
        assert_eq!(p.total, total, "worked {worked}");
    }
}

#[test]
fn monthly_half_cent_salary_rounds_up_with_deduction() {
    let feb_part = Period::new(d(2026, 2, 9), d(2026, 2, 28)).unwrap();
    let p = PayCalculator::calculate(
        &monthly(dec!(1040.34), Currency::Usd),
        &req145(),
        &feb_part,
        6525,
    );
    assert_eq!(p.required_minutes, dec!(6525));
    assert_eq!(p.regular_pay, dec!(780.26));
    assert_eq!(p.total, dec!(780.26));
}

#[test]
fn zero_required_fallback_uses_required_hours_default() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    let r = RequiredHours::new(160, Default::default());
    let p = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &r, &weekend, 120);
    assert_eq!(p.hourly_rate, dec!(16.25));
    assert_eq!(p.overtime_pay, dec!(32.50));
}

#[test]
fn zero_required_fallback_with_zero_default_does_not_panic() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    let r = RequiredHours::new(0, Default::default());
    let p = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &r, &weekend, 120);
    assert_eq!(p.hourly_rate, dec!(0.00));
    assert_eq!(p.total, dec!(0.00));
}

#[test]
fn partial_month_hourly_half_cent_is_independent_of_required() {
    let p = Period::new(d(2026, 11, 1), d(2026, 11, 20)).unwrap();
    let pay = PayCalculator::calculate(&hourly(dec!(15.15)), &req145(), &p, 7034);
    assert_eq!(pay.total, dec!(1776.09));
}

#[test]
fn partial_month_monthly_rate_half_cent_rounds_up() {
    let p = Period::new(d(2026, 10, 15), d(2026, 11, 20)).unwrap();
    let r = RequiredHours::new(150, Default::default());
    let pay = PayCalculator::calculate(&monthly(dec!(2600.25), Currency::Usd), &r, &p, 0);
    assert_eq!(pay.hourly_rate, dec!(17.34));
}

#[test]
fn zero_hour_month_with_deduction_pays_full_salary() {
    let r = RequiredHours::new(
        145,
        [(
            YearMonth {
                year: 2026,
                month: 8,
            },
            0,
        )]
        .into(),
    );
    let aug = Period::new(d(2026, 8, 1), d(2026, 8, 31)).unwrap();
    let s = monthly(dec!(2600), Currency::Usd);
    assert!(s.deduct_missing);
    let p = PayCalculator::calculate(&s, &r, &aug, 0);
    assert_eq!(p.regular_pay, dec!(2600.00));
    assert_eq!(p.total, dec!(2600.00));
}
