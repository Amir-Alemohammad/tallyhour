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

#[test]
fn year_month_parsing_is_strict() {
    for bad in [
        "2026-1", "+2026-11", "2026-00", "26-11", "2026-011", "2026/11", " 2026-11",
    ] {
        assert!(bad.parse::<YearMonth>().is_err(), "{bad} must be rejected");
    }
}

#[test]
fn year_month_serde_round_trips_as_string() {
    let ym: YearMonth = serde_json::from_str("\"2026-12\"").unwrap();
    assert_eq!(
        ym,
        YearMonth {
            year: 2026,
            month: 12
        }
    );
    assert_eq!(serde_json::to_string(&ym).unwrap(), "\"2026-12\"");
    assert!(serde_json::from_str::<YearMonth>("\"2026-1\"").is_err());
}

#[test]
fn period_deserialization_rejects_reversed_range() {
    let ok: Period = serde_json::from_str(r#"{"start":"2026-11-01","end":"2026-11-30"}"#).unwrap();
    assert_eq!(ok, Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap());
    assert!(
        serde_json::from_str::<Period>(r#"{"start":"2026-11-02","end":"2026-11-01"}"#).is_err()
    );
}
