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

    /// Alpha of the pixel under a viewBox point; the marks span x 192.5..831.5 and y
    /// 232.5..791.5, scaled to fill the width with a 1 px margin and centered vertically.
    fn alpha_at(&self, view_x: f64, view_y: f64) -> u8 {
        let scale = (self.side as f64 - 2.0) / 639.0;
        let top = (self.side as f64 - 559.0 * scale) / 2.0;
        let x = 1.0 + (view_x - 192.5) * scale;
        let y = top + (view_y - 232.5) * scale;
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
fn the_three_vertical_strokes_are_present() {
    let glyph = Probe::of(32);
    for x in [315.0, 512.0, 709.0] {
        assert_eq!(glyph.alpha_at(x, 512.0), 255, "stroke at {x}");
    }
    assert_eq!(glyph.alpha_at(413.0, 300.0), 0); // between strokes, above the diagonal
}

#[test]
fn the_diagonal_is_present() {
    let glyph = Probe::of(32);
    assert_eq!(glyph.alpha_at(374.0, 571.0), 255);
    assert_eq!(glyph.alpha_at(650.0, 453.0), 255);
    assert_eq!(glyph.alpha_at(374.0, 300.0), 0); // above the diagonal, between strokes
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
fn the_marks_keep_their_shape_at_smaller_sizes() {
    for size in [16, 22] {
        let glyph = Probe::of(size);
        for x in [315.0, 512.0, 709.0] {
            assert!(glyph.alpha_at(x, 512.0) >= 128, "stroke at {x}, {size} px");
        }
        assert!(glyph.alpha_at(374.0, 571.0) >= 128, "diagonal, {size} px");
        assert_eq!(glyph.alpha(0, 0), 0);
    }
}
