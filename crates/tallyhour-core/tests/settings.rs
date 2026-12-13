use chrono::NaiveTime;
use rust_decimal_macros::dec;
use tallyhour_core::constants::MAX_AMOUNT;
use tallyhour_core::types::{Currency, Overtime, PayMode, Settings, TrackingSettings};

#[test]
fn defaults_match_spec() {
    let s = Settings::default();
    assert_eq!(s.required_hours_default, 145);
    assert_eq!(s.pay_mode, PayMode::Monthly);
    assert!(s.deduct_missing);
    assert_eq!(s.overtime.factor(), dec!(1));
    assert_eq!(
        s.tracking.reminder_time,
        NaiveTime::from_hms_opt(9, 30, 0).unwrap()
    );
}

#[test]
fn missing_fields_fall_back_to_defaults_when_deserializing() {
    let s: Settings = serde_json::from_str(r#"{"currency":"IRT","amount":"180000000"}"#).unwrap();
    assert_eq!(s.currency, Currency::Irt);
    assert_eq!(s.amount, dec!(180000000));
    assert_eq!(s.required_hours_default, 145);
}

fn with_hours(hours: u32) -> Settings {
    Settings {
        required_hours_default: hours,
        ..Settings::default()
    }
}

fn with_tracking(tracking: TrackingSettings) -> Settings {
    Settings {
        tracking,
        ..Settings::default()
    }
}

#[test]
fn rejects_zero_required_hours_and_negative_amount() {
    assert!(with_hours(0).validate().is_err());
    let negative = Settings {
        amount: dec!(-1),
        ..Settings::default()
    };
    assert!(negative.validate().is_err());
    assert!(Settings::default().validate().is_ok());
}

#[test]
fn rejects_out_of_range_hours_and_zero_tracking_values() {
    assert!(with_hours(745).validate().is_err());
    assert!(with_hours(744).validate().is_ok());
    let idle = TrackingSettings {
        idle_minutes: 0,
        ..TrackingSettings::default()
    };
    assert!(with_tracking(idle).validate().is_err());
    let long = TrackingSettings {
        long_timer_hours: 0,
        ..TrackingSettings::default()
    };
    assert!(with_tracking(long).validate().is_err());
}

#[test]
fn overtime_factors_and_serde_names() {
    let cases = [
        (Overtime::X1, dec!(1), "\"1\""),
        (Overtime::X1_25, dec!(1.25), "\"1.25\""),
        (Overtime::X1_5, dec!(1.5), "\"1.5\""),
        (Overtime::X2, dec!(2), "\"2\""),
        (Overtime::Unpaid, dec!(0), "\"0\""),
    ];
    for (ot, factor, json) in cases {
        assert_eq!(ot.factor(), factor);
        assert_eq!(serde_json::to_string(&ot).unwrap(), json);
        assert_eq!(serde_json::from_str::<Overtime>(json).unwrap(), ot);
    }
}

#[test]
fn rejects_amount_with_more_than_four_decimal_places() {
    let with_amount = |amount| Settings {
        amount,
        ..Settings::default()
    };
    assert!(with_amount(dec!(10.1234)).validate().is_ok());
    assert!(with_amount(dec!(10.12345)).validate().is_err());
    assert!(with_amount(dec!(10.123400)).validate().is_ok());
}

#[test]
fn rejects_amount_above_maximum() {
    let with_amount = |amount| Settings {
        amount,
        ..Settings::default()
    };
    assert!(with_amount(MAX_AMOUNT).validate().is_ok());
    let err = with_amount(MAX_AMOUNT + dec!(0.0001))
        .validate()
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("invalid settings: amount must be at most {MAX_AMOUNT}")
    );
}
