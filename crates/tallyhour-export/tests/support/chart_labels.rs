use tallyhour_export::constants::CHART_LABELS_HEIGHT;
use tallyhour_export::pdf::PdfFonts;
use tallyhour_export::types::{LaidPage, PlacedText};

/// The week labels under the bars of a laid-out chart page.
pub struct ChartLabels;

impl ChartLabels {
    /// The texts between the chart's base line and the end of the label area.
    pub fn on(page: &LaidPage) -> Vec<&PlacedText> {
        let base = page.boxes[0].y + page.boxes[0].height;
        page.texts
            .iter()
            .filter(|t| t.y > base && t.y < base + CHART_LABELS_HEIGHT)
            .collect()
    }

    /// The labels on one baseline, left to right, as (left, right) spans.
    pub fn spans(labels: &[&PlacedText], line: f32, fonts: &PdfFonts) -> Vec<(f32, f32)> {
        let mut spans: Vec<(f32, f32)> = labels
            .iter()
            .filter(|t| (t.y - line).abs() < 0.01)
            .map(|t| (t.x, t.x + fonts.width(&t.text, t.size, t.weight)))
            .collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        spans
    }

    /// Panics when a label is cut with `…` or two labels on one line overlap.
    pub fn assert_whole_and_apart(page: &LaidPage, fonts: &PdfFonts, lines: [f32; 2], what: &str) {
        let labels = Self::on(page);
        assert!(labels.iter().all(|t| !t.text.contains('…')), "{what}: cut");
        for line in lines {
            for pair in Self::spans(&labels, line, fonts).windows(2) {
                assert!(pair[0].1 <= pair[1].0, "{what}: labels overlap {pair:?}");
            }
        }
    }
}
