use crate::constants::{
    RGBA_BYTES, TRAY_GLYPH_HAND_SIXTEENTHS, TRAY_GLYPH_OPAQUE, TRAY_GLYPH_RGB_LINUX,
    TRAY_GLYPH_RGB_MACOS, TRAY_GLYPH_STROKE_DIVISOR,
};

/// Draws the tray icon: a clock ring with one hand pointing up, in one opaque color on a
/// transparent square, without anti-aliasing. Each pixel is judged by its center.
pub struct TrayGlyph {
    center: f64,
    outer: f64,
    stroke: f64,
    hand: f64,
}

impl TrayGlyph {
    /// RGBA bytes, row by row, of a `size` × `size` glyph in `rgb`.
    pub fn rgba(size: u32, rgb: [u8; 3]) -> Vec<u8> {
        let glyph = TrayGlyph::of(size);
        let side = size as usize;
        let mut px = vec![0; side * side * RGBA_BYTES];
        for (index, pixel) in px.as_chunks_mut::<RGBA_BYTES>().0.iter_mut().enumerate() {
            if glyph.covers(index % side, index / side) {
                *pixel = [rgb[0], rgb[1], rgb[2], TRAY_GLYPH_OPAQUE];
            }
        }
        px
    }

    /// Black on macOS, where the menu bar recolors the template; light on the GNOME top bar.
    pub fn platform_rgb() -> [u8; 3] {
        if cfg!(target_os = "macos") {
            TRAY_GLYPH_RGB_MACOS
        } else {
            TRAY_GLYPH_RGB_LINUX
        }
    }

    fn of(size: u32) -> TrayGlyph {
        let size = f64::from(size);
        TrayGlyph {
            center: size / 2.0,
            outer: size / 2.0 - 1.0,
            stroke: size / TRAY_GLYPH_STROKE_DIVISOR,
            hand: size * TRAY_GLYPH_HAND_SIXTEENTHS / 16.0,
        }
    }

    fn covers(&self, x: usize, y: usize) -> bool {
        let dx = x as f64 + 0.5 - self.center;
        let dy = y as f64 + 0.5 - self.center;
        self.on_ring(dx, dy) || self.on_hand(dx, dy)
    }

    fn on_ring(&self, dx: f64, dy: f64) -> bool {
        let distance = dx.hypot(dy);
        distance <= self.outer && distance >= self.outer - self.stroke
    }

    /// The hand runs from the center straight up.
    fn on_hand(&self, dx: f64, dy: f64) -> bool {
        dx.abs() <= self.stroke / 2.0 && dy <= 0.0 && -dy <= self.hand
    }
}
