use tallyhour_core::duration::{DurationFormat, DurationParts};

#[test]
fn formats_hours_and_minutes() {
    assert_eq!(DurationFormat::hm(9045), "150:45");
    assert_eq!(DurationFormat::hm(0), "0:00");
    assert_eq!(DurationFormat::hm(125), "2:05");
    assert_eq!(DurationFormat::hm(-30), "0:00"); // negatives clamp to zero, as in the mockup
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
