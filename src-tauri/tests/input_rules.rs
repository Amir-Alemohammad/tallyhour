use tallyhour_lib::services::InputRules;

#[test]
fn whole_number_trims_and_checks_range() {
    assert_eq!(InputRules::whole_number(" 12 ", 0..=100), Some(12));
    assert_eq!(InputRules::whole_number("-1", 0..=100), None);
    assert_eq!(InputRules::whole_number("1.5", 0..=100), None);
    assert_eq!(InputRules::whole_number("", 0..=100), None);
    assert_eq!(InputRules::whole_number("101", 0..=100), None);
}

#[test]
fn trimmed_is_none_when_blank() {
    assert_eq!(InputRules::trimmed("  a "), Some("a"));
    assert_eq!(InputRules::trimmed("  "), None);
}
