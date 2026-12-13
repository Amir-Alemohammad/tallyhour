use tallyhour_lib::platform::{MenuLabel, TrayGlyph};

#[test]
fn the_glyph_is_a_ring_with_a_hand_on_transparency() {
    let px = TrayGlyph::rgba(32, [0xF2, 0xF4, 0xF5]);
    assert_eq!(px.len(), 32 * 32 * 4);
    let alpha = |x: usize, y: usize| px[(y * 32 + x) * 4 + 3];
    assert_eq!(alpha(0, 0), 0); // corner
    assert_eq!(alpha(16, 1), 255); // top of the ring
    assert_eq!(alpha(16, 12), 255); // the hand, above the center
    assert_eq!(alpha(10, 22), 0); // inside the ring, away from the hand
    assert!(px
        .chunks(4)
        .filter(|p| p[3] == 255)
        .all(|p| p[..3] == [0xF2, 0xF4, 0xF5]));
}

#[test]
fn the_glyph_has_no_anti_aliasing_and_no_hand_below_the_center() {
    let px = TrayGlyph::rgba(32, [0, 0, 0]);
    assert!(px.chunks(4).all(|p| p[3] == 0 || p[3] == 255));
    let alpha = |x: usize, y: usize| px[(y * 32 + x) * 4 + 3];
    assert_eq!(alpha(16, 20), 0); // below the center, inside the ring
    assert_eq!(alpha(16, 30), 255); // bottom of the ring
}

#[test]
fn a_menu_label_shows_an_ampersand_instead_of_a_mnemonic() {
    assert_eq!(MenuLabel::literal("R&D review"), "R&&D review");
    assert_eq!(MenuLabel::literal("Plain"), "Plain");
}
