use tallyhour_lib::platform::MenuLabel;

#[test]
fn a_menu_label_shows_an_ampersand_instead_of_a_mnemonic() {
    assert_eq!(MenuLabel::literal("R&D review"), "R&&D review");
    assert_eq!(MenuLabel::literal("Plain"), "Plain");
}
