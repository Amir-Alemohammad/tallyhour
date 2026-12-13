use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::{Overtime, PayMode};

#[test]
fn regular_and_overtime_labels_match_the_mockup() {
    assert_eq!(
        PayLabels::regular(PayMode::Monthly, true),
        "Salary for hours worked (up to required)"
    );
    assert_eq!(
        PayLabels::regular(PayMode::Monthly, false),
        "Salary for the period"
    );
    assert_eq!(PayLabels::regular(PayMode::Hourly, true), "Regular pay");
    assert_eq!(PayLabels::regular(PayMode::Hourly, false), "Regular pay");
    let all = [
        Overtime::X1,
        Overtime::X1_25,
        Overtime::X1_5,
        Overtime::X2,
        Overtime::Unpaid,
    ];
    assert_eq!(
        all.map(PayLabels::overtime_factor),
        ["1×", "1.25×", "1.5×", "2×", "unpaid"]
    );
}
