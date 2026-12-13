mod support;

use chrono::NaiveDate;
use support::utc;
use tallyhour_core::types::{CoreError, LocalSpan};
use tallyhour_core::zone::{LocalZone, SystemZone};

#[test]
fn system_zone_handles_berlin_dst() {
    std::env::set_var("TZ", "Europe/Berlin");
    let gap = LocalSpan::parse("2026-03-29", "02:30", "03:30").unwrap();
    assert!(matches!(
        gap.to_utc(&SystemZone),
        Err(CoreError::InvalidSpan(_))
    ));
    let ambiguous = NaiveDate::from_ymd_opt(2026, 10, 25)
        .unwrap()
        .and_hms_opt(2, 30, 0)
        .unwrap();
    assert_eq!(SystemZone.utc_ms(ambiguous), Some(utc(2026, 10, 25, 0, 30))); // earliest = CEST
}

#[test]
fn system_zone_reports_a_repeated_hour() {
    std::env::set_var("TZ", "Europe/Berlin");
    let night = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
    let repeated = night.and_hms_opt(2, 30, 0).unwrap();
    let after = night.and_hms_opt(3, 30, 0).unwrap();
    let skipped = NaiveDate::from_ymd_opt(2026, 3, 29)
        .unwrap()
        .and_hms_opt(2, 30, 0)
        .unwrap();
    assert_eq!(
        (
            SystemZone.is_ambiguous(repeated),
            SystemZone.is_ambiguous(after),
            SystemZone.is_ambiguous(skipped)
        ),
        (true, false, false)
    );
}
