use rust_decimal_macros::dec;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::number_text::NumberText;
use tallyhour_core::types::pay::PayDifference;
use tallyhour_core::types::{Currency, Rounding};

#[test]
fn number_text_rules() {
    assert_eq!(NumberText::percent(dec!(4115), dec!(9045)), "45.5");
    assert_eq!(NumberText::percent(dec!(1), dec!(0)), "0.0");
    assert_eq!(NumberText::hm_rounded(dec!(414.2857)), "6:54");
    assert_eq!(NumberText::hours_minutes_rounded(dec!(414.2857)), "6h 54m");
    assert_eq!(NumberText::whole_minutes(dec!(-0.5)), -1);
    assert_eq!(
        (
            NumberText::decimal_hours(4930),
            NumberText::decimal_hours(9045),
            NumberText::decimal_hours(0)
        ),
        ("82.17".into(), "150.75".into(), "0.00".into())
    );
}

#[test]
fn pay_difference_follows_rounded_minutes() {
    let extra = PayDifference::of_minutes(dec!(345));
    assert_eq!(
        (extra.extra, extra.minutes, extra.label(), extra.signed_hm()),
        (true, 345, "Extra hours", "+5:45".to_string())
    );
    let tiny = PayDifference::of_minutes(dec!(-0.4));
    assert_eq!((tiny.extra, tiny.signed_hm()), (true, "+0:00".to_string()));
    let missing = PayDifference::of_minutes(dec!(-45));
    assert_eq!(
        (
            missing.extra,
            missing.minutes,
            missing.label(),
            missing.signed_hm()
        ),
        (false, 45, "Missing hours", "−0:45".to_string())
    );
}

#[test]
fn pay_difference_reads_as_hours_and_minutes() {
    let extra = PayDifference::of_minutes(dec!(3254));
    assert_eq!(extra.signed_hours_minutes(), "+54h 14m");
    let missing = PayDifference::of_minutes(dec!(-170));
    assert_eq!(missing.signed_hours_minutes(), "−2h 50m");
    let zero = PayDifference::of_minutes(dec!(0));
    assert_eq!(zero.signed_hours_minutes(), "+0h 00m");
}

#[test]
fn pay_difference_keeps_its_sign_in_signed_minutes() {
    assert_eq!(PayDifference::of_minutes(dec!(345)).signed_minutes(), 345);
    assert_eq!(PayDifference::of_minutes(dec!(-45)).signed_minutes(), -45);
    assert_eq!(PayDifference::of_minutes(dec!(-0.4)).signed_minutes(), 0);
}

#[test]
fn plain_money_pads_decimals_without_grouping_or_symbol() {
    assert_eq!(MoneyFormat::plain(dec!(2600), Currency::Usd), "2600.00");
    assert_eq!(
        MoneyFormat::plain(dec!(2703.1034), Currency::Usd),
        "2703.10"
    );
    assert_eq!(
        MoneyFormat::plain(dec!(2000000.4), Currency::Irt),
        "2000000"
    );
    assert_eq!(MoneyFormat::plain(dec!(-5), Currency::Eur), "-5.00");
}

#[test]
fn rounding_exposes_its_step_in_minutes() {
    assert_eq!(
        (
            Rounding::Off.minutes(),
            Rounding::Min5.minutes(),
            Rounding::Min30.minutes()
        ),
        (None, Some(5), Some(30))
    );
}

#[test]
fn plain_money_never_prints_negative_zero() {
    assert_eq!(MoneyFormat::plain(dec!(-0.001), Currency::Usd), "0.00");
    assert_eq!(MoneyFormat::plain(dec!(-0.4), Currency::Irt), "0");
}
