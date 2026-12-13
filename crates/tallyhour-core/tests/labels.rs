mod support;

use support::d;
use tallyhour_core::labels::DateLabels;

#[test]
fn weekday_number_reads_mon_7() {
    assert_eq!(DateLabels::weekday_number(d(2026, 12, 7)), "Mon 7");
    assert_eq!(DateLabels::weekday_number(d(2026, 12, 13)), "Sun 13");
}
