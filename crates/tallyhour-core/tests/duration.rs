use tallyhour_core::duration::{DurationFormat, DurationParts};

#[test]
fn formats_hours_and_minutes() {
    assert_eq!(DurationFormat::hm(9045), "150:45");
    assert_eq!(DurationFormat::hm(0), "0:00");
    assert_eq!(DurationFormat::hm(125), "2:05");
    assert_eq!(DurationFormat::hm(-30), "0:00"); // negatives clamp to zero, as in the mockup
}

#[test]
fn formats_hours_and_minutes_with_unit_letters() {
    assert_eq!(DurationFormat::hours_minutes(0), "0h 00m");
    assert_eq!(DurationFormat::hours_minutes(345), "5h 45m");
    assert_eq!(DurationFormat::hours_minutes(8700), "145h 00m");
    assert_eq!(DurationFormat::hours_minutes(72185), "1203h 05m");
    assert_eq!(DurationFormat::hours_minutes(-30), "0h 00m");
}

#[test]
fn splits_into_parts() {
    assert_eq!(
        DurationFormat::parts(9045),
        DurationParts {
            hours: 150,
            minutes: 45
        }
    );
}

#[test]
fn formats_a_running_clock_and_rounds_minutes_half_up() {
    assert_eq!(DurationFormat::hms(5_045_000), "1:24:05");
    assert_eq!(DurationFormat::hms(36_000_999), "10:00:00");
    assert_eq!(DurationFormat::hms(999), "0:00:00");
    assert_eq!(DurationFormat::hms(-5), "0:00:00");
    assert_eq!(DurationFormat::minutes_of(29_999), 0);
    assert_eq!(DurationFormat::minutes_of(30_000), 1);
}

#[test]
fn formats_whole_seconds_as_a_clock() {
    assert_eq!(DurationFormat::hms_from_seconds(0), "0:00:00");
    assert_eq!(DurationFormat::hms_from_seconds(14_652), "4:04:12");
    assert_eq!(DurationFormat::hms_from_seconds(137_645), "38:14:05");
    assert_eq!(DurationFormat::hms_from_seconds(-3), "0:00:00");
}
