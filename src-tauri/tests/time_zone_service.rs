mod support;

use support::zone_fixture::ZoneFixture;
use tallyhour_core::zone::AppZone;
use tallyhour_lib::app::LiveZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::TimeZoneService;

#[test]
fn default_is_system() {
    let db = ZoneFixture::database_with(None);
    let live = LiveZone::load(&db);
    let view = TimeZoneService::new(&db, &live)
        .current(ZoneFixture::now())
        .unwrap();
    assert_eq!(view.choice, None);
    assert!(view.is_system);
}

#[test]
fn set_named_saves_and_updates_live() {
    let db = ZoneFixture::database_with(None);
    let live = LiveZone::new(AppZone::from_setting(None));
    let view = TimeZoneService::new(&db, &live)
        .set(Some("Asia/Tehran".into()), ZoneFixture::now())
        .unwrap();
    assert_eq!(view.choice.as_deref(), Some("Asia/Tehran"));
    assert!(!view.is_system);
    assert_eq!(live.name(), "Asia/Tehran");
    assert_eq!(ZoneFixture::saved(&db).as_deref(), Some("Asia/Tehran"));
}

#[test]
fn set_unknown_is_refused() {
    let db = ZoneFixture::database_with(Some("Asia/Tehran"));
    let live = LiveZone::load(&db);
    let error = TimeZoneService::new(&db, &live)
        .set(Some("Mars/Base".into()), ZoneFixture::now())
        .unwrap_err();
    assert!(matches!(&error, AppError::InvalidInput(m) if m == "Unknown time zone: Mars/Base"));
    assert_eq!(ZoneFixture::saved(&db).as_deref(), Some("Asia/Tehran"));
    assert_eq!(live.name(), "Asia/Tehran");
}

#[test]
fn set_none_returns_to_system() {
    let db = ZoneFixture::database_with(Some("Asia/Tehran"));
    let live = LiveZone::load(&db);
    let view = TimeZoneService::new(&db, &live)
        .set(None, ZoneFixture::now())
        .unwrap();
    assert!(view.is_system);
    assert_eq!(view.choice, None);
    assert!(live.is_system());
    assert_eq!(ZoneFixture::saved(&db), None);
}

#[test]
fn options_first_is_system() {
    let db = ZoneFixture::database_with(None);
    let live = LiveZone::load(&db);
    let options = TimeZoneService::new(&db, &live).options(ZoneFixture::now());
    assert_eq!(options[0].name, live.name());
    assert_eq!(options[0].label, format!("System ({})", live.name()));
    assert!(options.len() > 1);
}

#[test]
fn label_has_offset() {
    let db = ZoneFixture::database_with(Some("Asia/Tehran"));
    let live = LiveZone::load(&db);
    let view = TimeZoneService::new(&db, &live)
        .current(ZoneFixture::now())
        .unwrap();
    assert_eq!(view.name, "Asia/Tehran");
    assert_eq!(view.label, "Asia/Tehran (UTC+03:30)");
}

#[test]
fn options_first_is_system_even_when_a_zone_is_chosen() {
    let db = ZoneFixture::database_with(Some("Asia/Tehran"));
    let live = LiveZone::load(&db);
    let options = TimeZoneService::new(&db, &live).options(ZoneFixture::now());
    assert_eq!(options[0].name, LiveZone::system_name());
    assert!(options[0].label.starts_with("System ("));
}

#[test]
fn unknown_saved_zone_shows_the_system_fallback() {
    let db = ZoneFixture::database_with(Some("Mars/Base"));
    let live = LiveZone::load(&db);
    let view = TimeZoneService::new(&db, &live)
        .current(ZoneFixture::now())
        .unwrap();
    assert_eq!(view.choice, None);
    assert!(view.is_system);
}
