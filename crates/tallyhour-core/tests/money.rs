use rust_decimal_macros::dec;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::types::{Currency, Rounding};

#[test]
fn formats_each_currency() {
    assert_eq!(
        MoneyFormat::format(dec!(2703.1034), Currency::Usd),
        "$2,703.10"
    );
    assert_eq!(
        MoneyFormat::format(dec!(2703.105), Currency::Eur),
        "€2,703.11"
    );
    assert_eq!(
        MoneyFormat::format(dec!(187137931.03), Currency::Irt),
        "187,137,931 IRT"
    );
    assert_eq!(MoneyFormat::format(dec!(0), Currency::Usd), "$0.00");
}

#[test]
fn formats_negative_amounts() {
    assert_eq!(MoneyFormat::format(dec!(-5), Currency::Usd), "-$5.00");
    assert_eq!(MoneyFormat::format(dec!(-5), Currency::Eur), "-€5.00");
    assert_eq!(MoneyFormat::format(dec!(-5), Currency::Irt), "-5 IRT");
}

#[test]
fn huge_irt_amounts_do_not_overflow() {
    assert_eq!(
        MoneyFormat::format(dec!(9000000000) * dec!(12), Currency::Irt),
        "108,000,000,000 IRT"
    );
}

#[test]
fn rounds_half_away_from_zero() {
    assert_eq!(MoneyFormat::round(dec!(0.005), Currency::Usd), dec!(0.01));
    assert_eq!(
        MoneyFormat::round(dec!(1241379.5), Currency::Irt),
        dec!(1241380)
    );
}

#[test]
fn currency_metadata() {
    assert_eq!(Currency::Irt.decimals(), 0);
    assert_eq!(Currency::Eur.code(), "EUR");
}

#[test]
fn rounding_serde_names() {
    assert_eq!(serde_json::to_string(&Rounding::Min15).unwrap(), "\"15\"");
    assert_eq!(
        serde_json::from_str::<Rounding>("\"off\"").unwrap(),
        Rounding::Off
    );
    assert_eq!(serde_json::to_string(&Currency::Irt).unwrap(), "\"IRT\"");
}

#[test]
fn rounds_entry_minutes_to_nearest_step_half_up() {
    assert_eq!(Rounding::Off.apply(52), 52);
    assert_eq!(Rounding::Min15.apply(52), 45);
    assert_eq!(Rounding::Min15.apply(53), 60);
    assert_eq!(Rounding::Min5.apply(2), 0);
    assert_eq!(Rounding::Min30.apply(15), 30);
}

#[test]
fn number_is_the_formatted_amount_without_symbol() {
    assert_eq!(
        MoneyFormat::number(dec!(2703.1034), Currency::Usd),
        "2,703.10"
    );
    assert_eq!(MoneyFormat::number(dec!(2703.5), Currency::Irt), "2,704");
    assert_eq!(MoneyFormat::number(dec!(-5), Currency::Eur), "-5.00");
    assert_eq!(
        (
            Currency::Usd.symbol(),
            Currency::Irt.symbol(),
            Currency::Irt.symbol_after()
        ),
        ("$", "IRT", true)
    );
}
