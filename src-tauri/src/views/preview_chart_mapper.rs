use tallyhour_export::cell_text::CellText;
use tallyhour_export::constants::TOTAL_LABEL;
use tallyhour_export::types::{Cell, WeekChart};

use crate::types::{PreviewBar, PreviewChart};

/// The weekly chart as the dialog draws it: the PDF's texts and each bar's share of the tallest.
pub struct PreviewChartMapper;

impl PreviewChartMapper {
    pub fn chart(chart: &WeekChart) -> PreviewChart {
        let tallest = chart.tallest();
        PreviewChart {
            bars: chart
                .bars
                .iter()
                .map(|bar| PreviewBar {
                    label: bar.label.clone(),
                    value: CellText::printed_cell(&Cell::Minutes(bar.minutes)),
                    percent: Self::percent(bar.minutes, tallest),
                })
                .collect(),
            total_label: TOTAL_LABEL.to_string(),
            total: CellText::printed_cell(&Cell::Minutes(chart.total_minutes)),
        }
    }

    fn percent(minutes: i64, tallest: i64) -> u8 {
        if tallest <= 0 {
            return 0;
        }
        let share = (minutes * 100 + tallest / 2) / tallest;
        // Keeps a bad minutes value (negative) inside the 0..=100 bar range.
        share.clamp(0, 100) as u8
    }
}
