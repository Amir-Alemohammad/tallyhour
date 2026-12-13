use chrono::{NaiveDate, TimeZone, Utc};
use tallyhour_core::calendar::WorkCalendar;
use tallyhour_core::types::{Period, YearMonth};
use tallyhour_core::zone::{FixedOffsetZone, LocalZone};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn counts_weekdays_per_month() {
    assert_eq!(
        WorkCalendar::weekdays_in_month(YearMonth {
            year: 2026,
            month: 11
        }),
        21
    );
    assert_eq!(
        WorkCalendar::weekdays_in_month(YearMonth {
            year: 2026,
            month: 12
        }),
        23
    );
}

#[test]
fn counts_weekdays_of_a_month_inside_a_period() {
    let p = Period::new(d(2026, 11, 2), d(2026, 11, 6)).unwrap();
    assert_eq!(
        WorkCalendar::weekdays_in(
            &p,
            YearMonth {
                year: 2026,
                month: 11
            }
        ),
        5
    );
    let span = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    assert_eq!(
        span.months(),
        vec![
            YearMonth {
                year: 2026,
                month: 11
            },
            YearMonth {
                year: 2026,
                month: 12
            }
        ]
    );
}

#[test]
fn monday_of_a_sunday_is_the_previous_monday() {
    assert_eq!(WorkCalendar::monday_of(d(2026, 12, 13)), d(2026, 12, 7));
}

#[test]
fn fixed_zone_moves_late_utc_to_next_local_day() {
    // 2026-11-10 22:00 UTC is 2026-11-11 01:30 at UTC+03:30
    let zone = FixedOffsetZone::new(210);
    let utc = Utc
        .with_ymd_and_hms(2026, 11, 10, 22, 0, 0)
        .unwrap()
        .timestamp_millis();
    assert_eq!(zone.local(utc).date(), d(2026, 11, 11));
}

#[test]
fn rejects_reversed_period() {
    assert!(Period::new(d(2026, 11, 2), d(2026, 11, 1)).is_err());
    assert_eq!(
        "2026-11".parse::<YearMonth>().unwrap(),
        YearMonth {
            year: 2026,
            month: 11
        }
    );
    assert!("2026-13".parse::<YearMonth>().is_err());
}
