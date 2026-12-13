mod support;

use support::{d, t, ClockifyFixture};
use tallyhour_core::clockify::{ClockifyTable, ClockifyValues, DateOrderDetector};
use tallyhour_core::types::clockify::{ClockStyle, DateDetection, DateOrder};
use tallyhour_core::types::clockify_error::ClockifyError;
use DateOrder::*;

#[test]
fn parses_dates_in_each_order() {
    assert_eq!(
        ClockifyValues::date("11/03/2026", MonthFirst),
        Some(d(2026, 11, 3))
    );
    assert_eq!(
        ClockifyValues::date("25/11/2026", DayFirst),
        Some(d(2026, 11, 25))
    );
    assert_eq!(
        ClockifyValues::date("25.11.2026", DayFirst),
        Some(d(2026, 11, 25))
    );
    assert_eq!(
        ClockifyValues::date("2026-11-03", YearFirst),
        Some(d(2026, 11, 3))
    );
    assert_eq!(
        ClockifyValues::date("29/02/2024", DayFirst),
        Some(d(2024, 2, 29))
    );
    for (text, order) in [
        ("11/03/26", MonthFirst),
        ("31/02/2026", DayFirst),
        ("11/03/2026", YearFirst),
        ("11/03-2026", MonthFirst),
        ("2026/11-03", YearFirst),
        ("29/02/2025", DayFirst),
        ("", DayFirst),
    ] {
        assert_eq!(ClockifyValues::date(text, order), None, "{text}");
    }
}

#[test]
fn parses_12_and_24_hour_times_with_optional_seconds() {
    assert_eq!(
        ClockifyValues::time("09:30:00 AM"),
        Some((t(9, 30, 0), ClockStyle::H12))
    );
    assert_eq!(
        ClockifyValues::time("12:15:00 AM"),
        Some((t(0, 15, 0), ClockStyle::H12))
    );
    assert_eq!(
        ClockifyValues::time("12:00:00 PM"),
        Some((t(12, 0, 0), ClockStyle::H12))
    );
    assert_eq!(
        ClockifyValues::time("9:05pm"),
        Some((t(21, 5, 0), ClockStyle::H12))
    );
    assert_eq!(
        ClockifyValues::time("17:30:15"),
        Some((t(17, 30, 15), ClockStyle::H24))
    );
    for text in ["13:00 PM", "25:00", "9.30", ""] {
        assert_eq!(ClockifyValues::time(text), None, "{text}");
    }
}

#[test]
fn reads_billable_and_tags() {
    assert_eq!(
        ["Yes", "no", "TRUE", "", "maybe"].map(ClockifyValues::billable),
        [Some(true), Some(false), Some(true), Some(false), None]
    );
    assert_eq!(
        ClockifyValues::tags("backend, api,  backend ,,Team, team"),
        vec!["backend", "api", "Team"]
    );
}

#[test]
fn detects_the_date_order_or_asks() {
    let detect = |bytes: &[u8]| DateOrderDetector::detect(&ClockifyTable::read(bytes).unwrap());
    assert_eq!(
        detect(ClockifyFixture::US),
        Ok(DateDetection::Known(MonthFirst))
    );
    assert_eq!(
        detect(ClockifyFixture::DMY),
        Ok(DateDetection::Known(DayFirst))
    );
    assert_eq!(
        detect(ClockifyFixture::ISO),
        Ok(DateDetection::Known(YearFirst))
    );
    assert_eq!(
        detect(ClockifyFixture::AMBIGUOUS),
        Ok(DateDetection::Ambiguous)
    );
    assert_eq!(
        detect(ClockifyFixture::MIXED),
        Err(ClockifyError::MixedDateOrders)
    );
    assert_eq!(
        (DayFirst.label(), ClockStyle::H12.label()),
        ("DD/MM/YYYY", "12-hour")
    );
}

#[test]
fn a_date_impossible_in_every_order_is_not_evidence() {
    let table = ClockifyTable::read(ClockifyFixture::IMPOSSIBLE_DATE_ROW).unwrap();
    assert_eq!(
        DateOrderDetector::detect(&table),
        Ok(DateDetection::Known(DayFirst))
    );
}

#[test]
fn refuses_a_year_first_date_mixed_with_any_other_order() {
    for bytes in [
        ClockifyFixture::ISO_WITH_DAY_FIRST,
        ClockifyFixture::ISO_WITH_MONTH_FIRST,
        ClockifyFixture::ISO_WITH_EITHER_ORDER,
    ] {
        let table = ClockifyTable::read(bytes).unwrap();
        assert_eq!(
            DateOrderDetector::detect(&table),
            Err(ClockifyError::MixedDateOrders)
        );
    }
}
