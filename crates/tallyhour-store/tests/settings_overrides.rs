mod support;

use rust_decimal_macros::dec;
use support::migrated;
use tallyhour_core::types::{Currency, Settings, YearMonth};
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;
use tallyhour_store::repos::settings::SettingsRepo;

#[test]
fn settings_default_then_round_trip() {
    let db = migrated();
    let repo = SettingsRepo::new(&db);
    assert_eq!(repo.load().unwrap(), Settings::default());
    let s = Settings {
        currency: Currency::Irt,
        amount: dec!(180000000),
        your_name: "Sample User".into(),
        ..Settings::default()
    };
    repo.save(&s).unwrap();
    assert_eq!(repo.load().unwrap(), s);
}

#[test]
fn invalid_settings_are_not_saved() {
    let db = migrated();
    let s = Settings {
        required_hours_default: 0,
        ..Settings::default()
    };
    assert!(matches!(
        SettingsRepo::new(&db).save(&s),
        Err(StoreError::Core(_))
    ));
    assert_eq!(SettingsRepo::new(&db).load().unwrap(), Settings::default());
}

#[test]
fn unparseable_stored_settings_are_a_serde_error() {
    let db = migrated();
    db.conn()
        .execute(
            "INSERT INTO settings (key, value) VALUES ('app', 'not json')",
            [],
        )
        .unwrap();
    assert!(matches!(
        SettingsRepo::new(&db).load(),
        Err(StoreError::Serde(_))
    ));
}

#[test]
fn overrides_feed_required_hours() {
    let db = migrated();
    let repo = MonthOverrideRepo::new(&db);
    let dec = YearMonth {
        year: 2026,
        month: 12,
    };
    repo.set(dec, 120).unwrap();
    repo.set(dec, 118).unwrap();
    let r = repo.required_hours(145).unwrap();
    assert_eq!(r.month_hours(dec), 118);
    assert_eq!(
        r.month_hours(YearMonth {
            year: 2026,
            month: 11
        }),
        145
    );
    repo.remove(dec).unwrap();
    assert!(repo.list().unwrap().is_empty());
}

#[test]
fn override_above_maximum_is_rejected() {
    let db = migrated();
    let repo = MonthOverrideRepo::new(&db);
    let dec = YearMonth {
        year: 2026,
        month: 12,
    };
    assert!(matches!(
        repo.set(dec, 745),
        Err(StoreError::InvalidOverride(_))
    ));
    assert!(repo.list().unwrap().is_empty());
}
