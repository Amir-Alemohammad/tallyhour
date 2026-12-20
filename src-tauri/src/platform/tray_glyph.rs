use crate::constants::{
    RGBA_BYTES, TRAY_GLYPH_MARGIN, TRAY_GLYPH_MARKS, TRAY_GLYPH_MARKS_BOUNDS,
    TRAY_GLYPH_MARK_RADIUS, TRAY_GLYPH_OPAQUE, TRAY_GLYPH_RGB_LINUX, TRAY_GLYPH_RGB_MACOS,
    TRAY_GLYPH_SUPERSAMPLE,
};

/// Draws the tray icon: the app icon's tally marks (three strokes and a diagonal, round caps)
/// in one color on a transparent square. Each pixel's alpha is the share of its 4 × 4
/// sub-samples that fall inside a mark.
pub struct TrayGlyph {
    /// The marks in pixel space, as `[x1, y1, x2, y2]`.
    marks: Vec<[f64; 4]>,
    /// Half the stroke width, in pixels.
    radius: f64,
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

    /// The marks scaled to fill the width less the margin, centered vertically.
    fn of(size: u32) -> TrayGlyph {
        let [left, top, right, bottom] = TRAY_GLYPH_MARKS_BOUNDS;
        let size = f64::from(size);
        let scale = (size - 2.0 * TRAY_GLYPH_MARGIN) / (right - left);
        let offset_x = TRAY_GLYPH_MARGIN - left * scale;
        let offset_y = (size - (bottom - top) * scale) / 2.0 - top * scale;
        TrayGlyph {
            marks: TRAY_GLYPH_MARKS
                .iter()
                .map(|[x1, y1, x2, y2]| {
                    [
                        x1 * scale + offset_x,
                        y1 * scale + offset_y,
                        x2 * scale + offset_x,
                        y2 * scale + offset_y,
                    ]
                })
                .collect(),
            radius: TRAY_GLYPH_MARK_RADIUS * scale,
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
        self.marks
            .iter()
            .any(|mark| Self::distance_to_segment(mark, x, y) <= self.radius)
    }

    /// Distance from a point to a segment: the capsule test of a stroke with round caps.
    fn distance_to_segment([x1, y1, x2, y2]: &[f64; 4], x: f64, y: f64) -> f64 {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let along = ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy);
        let t = along.clamp(0.0, 1.0);
        (x - (x1 + t * dx)).hypot(y - (y1 + t * dy))
    }
}
