mod support;

use support::Zones;
use tallyhour_core::zone::ZoneCatalog;

#[test]
fn contains_tehran_and_berlin_and_utc() {
    let names = ZoneCatalog::names();
    for wanted in ["Asia/Tehran", "Europe/Berlin", "UTC"] {
        assert!(names.contains(&wanted), "{wanted} missing");
    }
}

#[test]
fn excludes_etc_and_bare_names_except_utc() {
    let names = ZoneCatalog::names();
    assert!(!names.contains(&"Etc/GMT+3"));
    assert!(!names.contains(&"EST"));
    assert!(names
        .iter()
        .all(|name| *name == "UTC" || name.contains('/')));
}

#[test]
fn is_sorted() {
    let names = ZoneCatalog::names();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
}

#[test]
fn tehran_label() {
    assert_eq!(
        Zones::label_in_december("Asia/Tehran"),
        "Asia/Tehran (UTC+03:30)"
    );
}

#[test]
fn los_angeles_label_winter() {
    assert_eq!(
        Zones::label_in_december("America/Los_Angeles"),
        "America/Los_Angeles (UTC-08:00)"
    );
}
