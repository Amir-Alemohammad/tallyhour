use tallyhour_core::name_key::NameKey;

#[test]
fn outer_blanks_and_unicode_case_are_ignored() {
    assert_eq!(NameKey::of(" Ärger "), NameKey::of("ärger"));
}

#[test]
fn ascii_case_is_ignored() {
    assert_eq!(NameKey::of("A"), NameKey::of("a"));
}

#[test]
fn different_names_differ() {
    assert_ne!(NameKey::of("a"), NameKey::of("b"));
}

#[test]
fn inner_blanks_are_kept() {
    assert_ne!(NameKey::of("ab"), NameKey::of("a b"));
}
