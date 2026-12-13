use rust_decimal_macros::dec;
use tallyhour_core::types::{CoreError, Ratio};

fn r(num: i64, den: i64) -> Ratio {
    Ratio::from_int(num)
        .checked_div(Ratio::from_int(den))
        .unwrap()
}

#[test]
fn rounds_half_away_from_zero() {
    assert_eq!(r(1776085, 1000).round_to_decimal(2).unwrap(), dec!(1776.09));
    assert_eq!(
        r(-1776085, 1000).round_to_decimal(2).unwrap(),
        dec!(-1776.09)
    );
    assert_eq!(r(1776084, 1000).round_to_decimal(2).unwrap(), dec!(1776.08));
    assert_eq!(r(5, 2).round_to_decimal(0).unwrap(), dec!(3));
    assert_eq!(r(-5, 2).round_to_decimal(0).unwrap(), dec!(-3));
}

#[test]
fn rounded_value_keeps_currency_scale() {
    assert_eq!(
        r(2600, 1).round_to_decimal(2).unwrap().to_string(),
        "2600.00"
    );
}

#[test]
fn normalizes_by_gcd_and_sign() {
    assert_eq!(r(6, 4), r(3, 2));
    assert_eq!(r(1, -2), r(-1, 2));
    assert_eq!(r(1, 3).checked_add(r(1, 6)).unwrap(), r(1, 2));
    assert_eq!(r(1, 2).checked_sub(r(1, 2)).unwrap(), Ratio::from_int(0));
    assert!(r(0, 7).is_zero());
}

#[test]
fn arithmetic_is_exact() {
    assert_eq!(r(1, 3).checked_mul(r(3, 1)).unwrap(), Ratio::from_int(1));
    assert_eq!(r(2, 3).min(r(3, 4)).unwrap(), r(2, 3));
    assert_eq!(r(2, 3).max(r(3, 4)).unwrap(), r(3, 4));
    assert_eq!(Ratio::from_decimal(dec!(15.15)), r(303, 20));
    assert_eq!(
        r(1, 3).to_decimal() * dec!(3),
        dec!(0.9999999999999999999999999999)
    );
}

#[test]
fn zero_division_and_overflow_are_errors() {
    assert_eq!(
        Ratio::from_int(1).checked_div(Ratio::from_int(0)),
        Err(CoreError::ArithmeticOverflow)
    );
    let big = Ratio::from_int(i64::MAX);
    let huge = big.checked_mul(big).unwrap();
    assert_eq!(huge.checked_mul(huge), Err(CoreError::ArithmeticOverflow));
    assert_eq!(
        huge.round_to_decimal(28),
        Err(CoreError::ArithmeticOverflow)
    );
}

#[test]
fn add_and_sub_reduce_by_denominator_gcd_before_multiplying() {
    let big = Ratio::from_int(i64::MAX);
    let huge = big.checked_mul(big).unwrap();
    let tiny = Ratio::from_int(1).checked_div(huge).unwrap();
    let two_tiny = Ratio::from_int(2).checked_div(huge).unwrap();
    assert_eq!(tiny.checked_add(tiny).unwrap(), two_tiny);
    assert_eq!(two_tiny.checked_sub(tiny).unwrap(), tiny);
}

#[test]
fn rounding_beyond_28_decimals_is_an_error_not_a_panic() {
    assert_eq!(
        r(1, 3).round_to_decimal(40),
        Err(CoreError::ArithmeticOverflow)
    );
    assert!(r(1, 3).round_to_decimal(28).is_ok());
}
