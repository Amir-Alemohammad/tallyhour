mod support;

use chrono::NaiveDate;
use support::zone_fixture::ZoneFixture;
use support::{d, utc};
use tallyhour_core::zone::{AppZone, LocalZone, NamedZone};
use tallyhour_lib::app::LiveZone;

fn tehran() -> AppZone {
    AppZone::Named(NamedZone::parse("Asia/Tehran").unwrap())
}

fn local_date(zone: &dyn LocalZone, utc_ms: i64) -> NaiveDate {
    zone.local(utc_ms).date()
}

#[test]
fn live_zone_set_applies_to_clones() {
    let zone = LiveZone::new(AppZone::from_setting(None));
    let clone = zone.clone();
    zone.set(tehran());
    assert!(!clone.is_system());
    assert_eq!(clone.name(), "Asia/Tehran");
    assert_eq!(
        local_date(&clone, utc(2026, 11, 30, 22, 45)),
        d(2026, 12, 1)
    );
}

#[test]
fn load_reads_setting() {
    let zone = ZoneFixture::live(Some("Asia/Tehran"));
    assert_eq!(zone.name(), "Asia/Tehran");
    assert_eq!(local_date(&zone, utc(2026, 11, 30, 22, 45)), d(2026, 12, 1));
}

#[test]
fn load_unknown_is_system() {
    assert!(ZoneFixture::live(Some("Mars/Base")).is_system());
    assert!(ZoneFixture::live(None).is_system());
}

#[test]
fn poisoned_lock_still_reads() {
    let zone = ZoneFixture::live(Some("Asia/Tehran"));
    let writer = zone.clone();
    let panicked = std::thread::spawn(move || writer.update(|_| panic!("poison the lock"))).join();
    assert!(panicked.is_err());
    assert_eq!(local_date(&zone, utc(2026, 11, 30, 22, 45)), d(2026, 12, 1));
    zone.set(AppZone::from_setting(None));
    assert!(zone.is_system());
}
