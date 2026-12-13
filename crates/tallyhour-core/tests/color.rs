use tallyhour_core::color::HexColor;

#[test]
fn hex_color_needs_a_hash_and_six_hex_digits() {
    assert!(HexColor::is_valid("#4C8DFF"));
    assert!(HexColor::is_valid("#4c8dff"));
    assert!(!HexColor::is_valid("#12345G"));
    assert!(!HexColor::is_valid("#FFF"));
    assert!(!HexColor::is_valid("4C8DFF"));
    assert!(!HexColor::is_valid("#4C8DFF0"));
    assert!(!HexColor::is_valid("red;background:url(x)"));
}
