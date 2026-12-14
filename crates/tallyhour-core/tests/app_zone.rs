use tallyhour_core::zone::AppZone;

#[test]
fn none_is_system() {
    assert!(AppZone::from_setting(None).is_system());
}

#[test]
fn unknown_falls_back_to_system() {
    assert!(AppZone::from_setting(Some("Mars/Base")).is_system());
}

#[test]
fn named_resolves() {
    let zone = AppZone::from_setting(Some("Asia/Tehran"));
    assert!(!zone.is_system());
    assert_eq!(zone.name("Europe/Madrid"), "Asia/Tehran");
}

#[test]
fn system_name_passthrough() {
    let zone = AppZone::from_setting(None);
    assert_eq!(zone.name("Europe/Madrid"), "Europe/Madrid");
}
