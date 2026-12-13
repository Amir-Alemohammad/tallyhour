mod support;

use chrono::NaiveDate;
use support::utc;
use tallyhour_core::period_range::PeriodRange;
use tallyhour_core::types::{CoreError, LocalSpan, Period};
use tallyhour_core::zone::{FixedOffsetZone, LocalZone};

#[test]
fn span_resolves_in_fixed_zone() {
    let zone = FixedOffsetZone::new(210); // UTC+3:30
    let span = LocalSpan::parse("2026-11-03", "09:00", "10:30").unwrap();
    assert_eq!(
        span.to_utc(&zone).unwrap(),
        (utc(2026, 11, 3, 5, 30), utc(2026, 11, 3, 7, 0))
    );
}

#[test]
fn the_utc_zone_has_no_offset() {
    let zone = FixedOffsetZone::utc();
    let noon = NaiveDate::from_ymd_opt(2026, 11, 3)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    assert_eq!(
        (zone.utc_ms(noon), zone.local(utc(2026, 11, 3, 12, 0))),
        (Some(utc(2026, 11, 3, 12, 0)), noon)
    );
}

#[test]
fn earlier_end_means_next_day() {
    let (start, end) = LocalSpan::parse("2026-11-03", "23:30", "01:15")
        .unwrap()
        .to_utc(&FixedOffsetZone::new(0))
        .unwrap();
    assert_eq!(end - start, 105 * 60_000);
}

#[test]
fn equal_times_and_bad_text_are_rejected() {
    let zone = FixedOffsetZone::new(0);
    assert!(matches!(
        LocalSpan::parse("2026-11-03", "09:00", "09:00")
            .unwrap()
            .to_utc(&zone),
        Err(CoreError::InvalidSpan(_))
    ));
    for (d, f, t) in [
        ("2026-13-01", "09:00", "10:00"),
        ("2026-1-5", "09:00", "10:00"),
        ("2026-11-03", "930", "10:00"),
        ("2026-11-03", "24:00", "10:00"),
        ("2026-11-03", "9:30", "10:00"),
    ] {
        assert!(
            matches!(LocalSpan::parse(d, f, t), Err(CoreError::InvalidSpan(_))),
            "{d} {f} {t}"
        );
    }
}

#[test]
fn of_entry_round_trips_and_formats() {
    let zone = FixedOffsetZone::new(210);
    let span = LocalSpan::of_entry(utc(2026, 12, 10, 21, 0), utc(2026, 12, 10, 22, 30), &zone);
    assert_eq!(
        (span.date_text(), span.from_text(), span.to_text()),
        ("2026-12-11".into(), "00:30".into(), "02:00".into())
    );
}

#[test]
fn of_start_gives_date_and_start_time() {
    let zone = FixedOffsetZone::new(210);
    let span = LocalSpan::of_start(utc(2026, 12, 10, 21, 0), &zone);
    assert_eq!(
        (span.date_text(), span.from_text()),
        ("2026-12-11".into(), "00:30".into())
    );
}

#[test]
fn utc_bounds_do_not_panic_at_date_limits() {
    let (from, to) = PeriodRange::utc_bounds(&Period::new(NaiveDate::MAX, NaiveDate::MAX).unwrap());
    assert!(from < to);
    let (from, to) = PeriodRange::utc_bounds(&Period::new(NaiveDate::MIN, NaiveDate::MIN).unwrap());
    assert!(from < to);
}
