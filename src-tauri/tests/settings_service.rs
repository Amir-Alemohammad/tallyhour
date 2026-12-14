mod support;

use support::migrated;
use support::zone_fixture::ZoneFixture;
use tallyhour_core::types::{Settings, SettingsField, ThemeChoice};
use tallyhour_lib::services::{SettingsService, ThemeService};
use tallyhour_lib::types::{FieldError, SettingsForm};
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

/// The stored form with one text field replaced.
fn with(db: &Database, field: &str, text: &str) -> SettingsForm {
    let mut form = SettingsService::new(db).form().unwrap();
    match field {
        "amount" => form.amount = text.into(),
        "required_hours" => form.required_hours = text.into(),
        "idle_minutes" => form.idle_minutes = text.into(),
        "long_timer_hours" => form.long_timer_hours = text.into(),
        "reminder_time" => form.reminder_time = text.into(),
        other => panic!("unknown field {other}"),
    }
    form
}

#[test]
fn defaults_come_back_as_form_text() {
    let db = migrated();
    let form = SettingsService::new(&db).form().unwrap();
    assert_eq!(
        (
            form.amount.as_str(),
            form.required_hours.as_str(),
            form.reminder_time.as_str()
        ),
        ("0", "145", "09:30")
    );
    assert_eq!(
        (form.idle_minutes.as_str(), form.long_timer_hours.as_str()),
        ("10", "10")
    );
}

#[test]
fn a_valid_form_is_saved_and_normalized() {
    let db = migrated();
    let svc = SettingsService::new(&db);
    let mut form = svc.form().unwrap();
    form.amount = " 2600.50 ".into();
    form.required_hours = "150".into();
    form.your_name = "  Sam ".into();
    let saved = svc.save(&form).unwrap();
    assert_eq!(saved.error, None);
    assert_eq!(
        (saved.form.amount.as_str(), saved.form.your_name.as_str()),
        ("2600.5", "Sam")
    );
    assert_eq!(
        SettingsRepo::new(&db)
            .load()
            .unwrap()
            .required_hours_default,
        150
    );
}

#[test]
fn bad_text_names_the_field_and_saves_nothing() {
    let db = migrated();
    let svc = SettingsService::new(&db);
    for ((name, text), field, message) in [
        (
            ("amount", "2,600"),
            SettingsField::Amount,
            "Enter a number like 2600 or 18.50",
        ),
        (
            ("amount", "-1"),
            SettingsField::Amount,
            "Enter an amount of 0 or more",
        ),
        (
            ("required_hours", "0"),
            SettingsField::RequiredHours,
            "Enter whole hours from 1 to 744",
        ),
        (
            ("required_hours", "145.5"),
            SettingsField::RequiredHours,
            "Enter whole hours from 1 to 744",
        ),
        (
            ("idle_minutes", "abc"),
            SettingsField::IdleMinutes,
            "Enter at least 1 minute",
        ),
        (
            ("long_timer_hours", "0"),
            SettingsField::LongTimerHours,
            "Enter at least 1 hour",
        ),
        (
            ("reminder_time", "9:3"),
            SettingsField::ReminderTime,
            "Use a time like 09:30",
        ),
    ] {
        let result = svc.save(&with(&db, name, text)).unwrap();
        assert_eq!(
            result.error,
            Some(FieldError {
                field,
                message: message.into()
            }),
            "{name} = {text}"
        );
        assert_eq!(result.form, svc.form().unwrap());
    }
    assert_eq!(SettingsRepo::new(&db).load().unwrap(), Settings::default());
}

#[test]
fn saving_the_form_keeps_the_theme() {
    let db = migrated();
    ThemeService::new(&db)
        .set_theme(ThemeChoice::Light)
        .unwrap();
    let svc = SettingsService::new(&db);
    svc.save(&svc.form().unwrap()).unwrap();
    assert_eq!(ThemeService::new(&db).theme().unwrap(), ThemeChoice::Light);
}

#[test]
fn form_save_keeps_time_zone() {
    let db = ZoneFixture::database_with(Some("Asia/Tehran"));
    let form = SettingsService::new(&db).form().unwrap();
    SettingsService::new(&db).save(&form).unwrap();
    assert_eq!(ZoneFixture::saved(&db).as_deref(), Some("Asia/Tehran"));
}
