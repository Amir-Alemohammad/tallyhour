mod support;

use support::{d, t, utc, Zones};
use tallyhour_core::zone::{LocalZone, NamedZone};

#[test]
fn tehran_moves_late_madrid_entry_to_next_day() {
    let local = Zones::named("Asia/Tehran").local(utc(2026, 11, 30, 22, 45));
    assert_eq!(local, d(2026, 12, 1).and_time(t(2, 15, 0)));
}

#[test]
fn tehran_month_starts_at_2030_utc() {
    let start = d(2026, 12, 1).and_time(t(0, 0, 0));
    assert_eq!(
        Zones::named("Asia/Tehran").utc_ms(start),
        Some(utc(2026, 11, 30, 20, 30))
    );
}

#[test]
fn berlin_gap_is_none() {
    let gap = d(2026, 3, 29).and_time(t(2, 30, 0));
    assert_eq!(Zones::named("Europe/Berlin").utc_ms(gap), None);
}

#[test]
fn berlin_fallback_takes_earliest() {
    let repeated = d(2026, 10, 25).and_time(t(2, 30, 0));
    let berlin = Zones::named("Europe/Berlin");
    assert_eq!(berlin.utc_ms(repeated), Some(utc(2026, 10, 25, 0, 30)));
    assert!(berlin.is_ambiguous(repeated));
}

#[test]
fn unknown_name_is_none() {
    assert!(NamedZone::parse("Mars/Base").is_none());
}
