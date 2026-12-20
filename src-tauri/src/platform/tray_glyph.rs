use crate::constants::{
    RGBA_BYTES, TRAY_GLYPH_EDGE, TRAY_GLYPH_EXTENT, TRAY_GLYPH_HANDS, TRAY_GLYPH_MARGIN,
    TRAY_GLYPH_OPAQUE, TRAY_GLYPH_RGB_LINUX, TRAY_GLYPH_RGB_MACOS, TRAY_GLYPH_RING_CENTER,
    TRAY_GLYPH_RING_RADIUS, TRAY_GLYPH_STROKE_RADIUS, TRAY_GLYPH_SUPERSAMPLE,
};

/// Draws the tray icon: the app icon's clock (a ring and two round-capped hands) in one color
/// on a transparent square. Each pixel's alpha is the share of its 4 × 4 sub-samples that
/// fall inside the clock.
pub struct TrayGlyph {
    /// The ring's centre in pixel space.
    center: [f64; 2],
    /// Radius of the ring's centre line, in pixels.
    ring_radius: f64,
    /// The hands in pixel space, as `[x1, y1, x2, y2]`.
    hands: Vec<[f64; 4]>,
    /// Half the stroke width, in pixels.
    stroke_radius: f64,
}

impl TrayGlyph {
    /// RGBA bytes, row by row, of a `size` × `size` glyph in `rgb`.
    pub fn rgba(size: u32, rgb: [u8; 3]) -> Vec<u8> {
        let glyph = TrayGlyph::of(size);
        let side = size as usize;
        let mut px = vec![0; side * side * RGBA_BYTES];
        for (index, pixel) in px.as_chunks_mut::<RGBA_BYTES>().0.iter_mut().enumerate() {
            let alpha = glyph.alpha(index % side, index / side);
            if alpha > 0 {
                *pixel = [rgb[0], rgb[1], rgb[2], alpha];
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

    /// The clock scaled to fill the width less the margin.
    fn of(size: u32) -> TrayGlyph {
        let scale = (f64::from(size) - 2.0 * TRAY_GLYPH_MARGIN) / TRAY_GLYPH_EXTENT;
        let offset = TRAY_GLYPH_MARGIN - TRAY_GLYPH_EDGE * scale;
        let [center_x, center_y] = TRAY_GLYPH_RING_CENTER;
        TrayGlyph {
            center: [center_x * scale + offset, center_y * scale + offset],
            ring_radius: TRAY_GLYPH_RING_RADIUS * scale,
            hands: TRAY_GLYPH_HANDS
                .iter()
                .map(|hand| hand.map(|coordinate| coordinate * scale + offset))
                .collect(),
            stroke_radius: TRAY_GLYPH_STROKE_RADIUS * scale,
        }
    }

    fn alpha(&self, x: usize, y: usize) -> u8 {
        let grid = TRAY_GLYPH_SUPERSAMPLE;
        let covered = (0..grid * grid)
            .filter(|sample| {
                let sub_x = x as f64 + ((sample % grid) as f64 + 0.5) / grid as f64;
                let sub_y = y as f64 + ((sample / grid) as f64 + 0.5) / grid as f64;
                self.covers(sub_x, sub_y)
            })
            .count();
        (covered * usize::from(TRAY_GLYPH_OPAQUE) / (grid * grid)) as u8
    }

    fn covers(&self, x: f64, y: f64) -> bool {
        self.on_ring(x, y)
            || self
                .hands
                .iter()
                .any(|hand| Self::distance_to_segment(hand, x, y) <= self.stroke_radius)
    }

    /// The annulus: within half a stroke of the ring's centre line.
    fn on_ring(&self, x: f64, y: f64) -> bool {
        let [center_x, center_y] = self.center;
        ((x - center_x).hypot(y - center_y) - self.ring_radius).abs() <= self.stroke_radius
    }

    /// Distance from a point to a segment: the capsule test of a stroke with round caps.
    fn distance_to_segment([x1, y1, x2, y2]: &[f64; 4], x: f64, y: f64) -> f64 {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let along = ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy);
        let t = along.clamp(0.0, 1.0);
        (x - (x1 + t * dx)).hypot(y - (y1 + t * dy))
    }
}
