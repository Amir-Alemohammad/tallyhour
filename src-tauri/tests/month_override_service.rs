mod support;

use support::migrated;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::MonthOverrideService;
use tallyhour_lib::types::MonthOverrideView;

fn view(year_month: &str, hours: u32) -> MonthOverrideView {
    MonthOverrideView {
        year_month: year_month.to_string(),
        hours,
    }
}

#[test]
fn set_upserts_and_lists_newest_first() {
    let db = migrated();
    let svc = MonthOverrideService::new(&db);
    svc.set("2026-11", "120").unwrap();
    let list = svc.set("2026-12", "0").unwrap();
    assert_eq!(list, vec![view("2026-12", 0), view("2026-11", 120)]);
    assert_eq!(svc.set("2026-11", " 130 ").unwrap()[1].hours, 130);
    assert_eq!(svc.remove("2026-11").unwrap(), vec![view("2026-12", 0)]);
    assert_eq!(svc.list().unwrap(), vec![view("2026-12", 0)]);
}

#[test]
fn bad_month_or_hours_are_refused() {
    let db = migrated();
    let svc = MonthOverrideService::new(&db);
    assert_eq!(
        svc.set("2026-13", "10").unwrap_err(),
        AppError::InvalidInput("Pick a month".into())
    );
    assert_eq!(
        svc.remove("nope").unwrap_err(),
        AppError::InvalidInput("Pick a month".into())
    );
    for hours in ["745", "abc", "-1", "7.5", ""] {
        assert_eq!(
            svc.set("2026-11", hours).unwrap_err(),
            AppError::InvalidInput("Enter whole hours from 0 to 744".into())
        );
    }
    assert_eq!(svc.list().unwrap(), vec![]);
}
