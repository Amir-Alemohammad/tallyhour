mod support;

use rust_decimal_macros::dec;
use support::{d, migrated, utc};
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::{Currency, Period, Settings};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::services::{MonthOverrideService, SalaryPreviewService};
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::settings::SettingsRepo;

const WORKED_MINUTES: i64 = 9045;

fn november() -> Period {
    Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap()
}

/// Monthly 2600 for 145 required hours, overtime at 1x, deduction on, and one 150:45 entry.
fn database(currency: Currency) -> Database {
    let db = migrated();
    SettingsRepo::new(&db)
        .save(&Settings {
            currency,
            amount: dec!(2600),
            ..Settings::default()
        })
        .unwrap();
    let start = utc(2026, 11, 2, 8, 0);
    EntryRepo::new(&db)
        .create(&EntryDraft {
            description: "work".into(),
            project_id: None,
            billable: true,
            tag_ids: Vec::new(),
            start_utc_ms: start,
            end_utc_ms: Some(start + WORKED_MINUTES * 60_000),
        })
        .unwrap();
    db
}

#[test]
fn spec_example_november_at_2600() {
    let db = database(Currency::Usd);
    let zone = FixedOffsetZone::new(0);
    let p = SalaryPreviewService::new(&db, &zone)
        .preview(november())
        .unwrap();
    assert_eq!(p.period_label, "Nov 1 – Nov 30, 2026");
    assert_eq!(
        (p.worked.as_str(), p.required.as_str()),
        ("150:45", "145:00")
    );
    assert_eq!(
        (p.hourly_rate.as_str(), p.regular_pay.as_str()),
        ("$17.93", "$2,600.00")
    );
    assert_eq!(p.regular_label, "Salary for hours worked (up to required)");
    assert_eq!(
        (
            p.overtime_hours.as_str(),
            p.overtime_factor.as_str(),
            p.overtime_pay.as_str()
        ),
        ("5:45", "1×", "$103.10")
    );
    assert_eq!(p.total, "$2,703.10");
}

#[test]
fn a_month_override_changes_required_hours_and_rate() {
    let db = database(Currency::Usd);
    MonthOverrideService::new(&db)
        .set("2026-11", "120")
        .unwrap();
    let zone = FixedOffsetZone::new(0);
    let p = SalaryPreviewService::new(&db, &zone)
        .preview(november())
        .unwrap();
    assert_eq!(
        (
            p.required.as_str(),
            p.hourly_rate.as_str(),
            p.overtime_pay.as_str(),
            p.total.as_str()
        ),
        ("120:00", "$21.67", "$666.25", "$3,266.25")
    );
}

#[test]
fn irt_relabels_without_converting() {
    let db = database(Currency::Irt);
    let zone = FixedOffsetZone::new(0);
    let p = SalaryPreviewService::new(&db, &zone)
        .preview(november())
        .unwrap();
    assert_eq!(p.total, "2,703 IRT");
}
