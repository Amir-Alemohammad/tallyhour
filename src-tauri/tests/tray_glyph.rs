use tallyhour_lib::constants::{TRAY_GLYPH_EDGE, TRAY_GLYPH_EXTENT};
use tallyhour_lib::platform::TrayGlyph;

const RGB: [u8; 3] = [0xF2, 0xF4, 0xF5];

/// A rendered glyph that can be probed in the app icon's 1024 viewBox coordinates.
struct Probe {
    px: Vec<u8>,
    side: usize,
}

impl Probe {
    fn of(size: usize) -> Probe {
        Probe {
            px: TrayGlyph::rgba(size as u32, RGB),
            side: size,
        }
    }

    fn alpha(&self, x: usize, y: usize) -> u8 {
        self.px[(y * self.side + x) * 4 + 3]
    }

    /// Alpha of the pixel under a viewBox point; the clock's outer edge spans the glyph edge and
    /// extent on both axes, scaled to fill the width with a 1 px margin.
    fn alpha_at(&self, view_x: f64, view_y: f64) -> u8 {
        let scale = (self.side as f64 - 2.0) / TRAY_GLYPH_EXTENT;
        let x = 1.0 + (view_x - TRAY_GLYPH_EDGE) * scale;
        let y = 1.0 + (view_y - TRAY_GLYPH_EDGE) * scale;
        self.alpha(x as usize, y as usize)
    }
}

#[test]
fn the_corners_are_transparent() {
    let glyph = Probe::of(32);
    for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
        assert_eq!(glyph.alpha(x, y), 0);
    }
}

#[test]
fn the_inside_of_the_ring_away_from_the_hands_is_transparent() {
    let glyph = Probe::of(32);
    for (x, y) in [
        (700.0, 400.0),
        (330.0, 400.0),
        (700.0, 650.0),
        (330.0, 640.0),
    ] {
        assert_eq!(glyph.alpha_at(x, y), 0, "inside at {x},{y}");
    }
}

#[test]
fn the_ring_is_present_at_the_compass_points() {
    let glyph = Probe::of(32);
    for (name, x, y) in [
        ("N", 512.0, 222.0),
        ("E", 802.0, 512.0),
        ("S", 512.0, 802.0),
        ("W", 222.0, 512.0),
    ] {
        assert_eq!(glyph.alpha_at(x, y), 255, "ring at {name}");
    }
}

#[test]
fn both_hands_are_present() {
    let glyph = Probe::of(32);
    assert_eq!(glyph.alpha_at(512.0, 420.0), 255); // the long hand
    assert_eq!(glyph.alpha_at(454.0, 551.0), 255); // the short hand
}

#[test]
fn the_edges_are_anti_aliased() {
    let glyph = Probe::of(32);
    assert!(glyph.px.chunks(4).any(|p| p[3] > 0 && p[3] < 255));
}

#[test]
fn every_visible_pixel_carries_the_color() {
    let glyph = Probe::of(32);
    assert_eq!(glyph.px.len(), 32 * 32 * 4);
    assert!(glyph
        .px
        .chunks(4)
        .filter(|p| p[3] > 0)
        .all(|p| p[..3] == RGB));
}

#[test]
fn the_clock_keeps_its_shape_at_smaller_sizes() {
    for size in [16, 22] {
        let glyph = Probe::of(size);
        for (x, y) in [
            (512.0, 222.0),
            (802.0, 512.0),
            (512.0, 802.0),
            (222.0, 512.0),
        ] {
            assert!(glyph.alpha_at(x, y) >= 128, "ring at {x},{y}, {size} px");
        }
        assert!(glyph.alpha_at(512.0, 420.0) >= 128, "long hand, {size} px");
        assert_eq!(glyph.alpha(0, 0), 0);
    }
}
