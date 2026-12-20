use crate::cell_text::CellText;
use crate::constants::{
    BODY_SIZE, CELL_PADDING, CHART_BAR_AREA, CHART_BAR_MAX_WIDTH, CHART_BAR_SHARE, CHART_HEIGHT,
    CHART_LABEL_GAP, CHART_VALUE_GAP, CONTENT_WIDTH, MARGIN, PAGE_WIDTH, ROW_BASELINE, ROW_HEIGHT,
    SMALL_SIZE, TOTAL_LABEL,
};
use crate::pdf::{PageFlow, TextFit};
use crate::types::{Cell, FontWeight, Ink, TextStyle, WeekBar, WeekChart};

/// Places the weekly bar chart: bars in equal slots across the content width, the value above
/// each bar, the week label under the base line and a total line below. Never split across pages.
pub struct ChartLayout;

impl ChartLayout {
    pub fn place(flow: &mut PageFlow, chart: &WeekChart) {
        flow.ensure(CHART_HEIGHT);
        let base = flow.y() + SMALL_SIZE + CHART_VALUE_GAP + CHART_BAR_AREA;
        let slot = CONTENT_WIDTH / chart.bars.len() as f32;
        let tallest = chart.tallest();
        for (index, bar) in chart.bars.iter().enumerate() {
            let center = MARGIN + slot * (index as f32 + 0.5);
            Self::bar(flow, bar, tallest, center, slot, base);
        }
        flow.rule(MARGIN, PAGE_WIDTH - MARGIN, base, Ink::Rule);
        flow.advance(CHART_HEIGHT - ROW_HEIGHT);
        Self::total_line(flow, chart.total_minutes);
    }

    /// The bar of one week with its value above and its label below; no bar for a zero week.
    fn bar(flow: &mut PageFlow, bar: &WeekBar, tallest: i64, center: f32, slot: f32, base: f32) {
        let height = if tallest > 0 {
            CHART_BAR_AREA * bar.minutes as f32 / tallest as f32
        } else {
            0.0
        };
        if height > 0.0 {
            let width = (slot * CHART_BAR_SHARE).min(CHART_BAR_MAX_WIDTH);
            flow.fill_box(center - width / 2.0, base - height, width, height, Ink::Bar);
        }
        let value = CellText::display(&Cell::Minutes(bar.minutes));
        flow.text_centered(
            center,
            base - height - CHART_VALUE_GAP,
            Self::label(),
            value,
        );
        let style = Self::label();
        let fitted = TextFit::fit(flow.fonts(), &bar.label, style.size, style.weight, slot);
        flow.text_centered(center, base + CHART_LABEL_GAP, style, fitted);
    }

    /// `Total` at the cell padding and the period total at the right edge, bold like a table total.
    fn total_line(flow: &mut PageFlow, total_minutes: i64) {
        let style = TextStyle {
            size: BODY_SIZE,
            weight: FontWeight::Bold,
            ink: Ink::Text,
        };
        flow.rule(MARGIN, PAGE_WIDTH - MARGIN, flow.y(), Ink::Rule);
        let baseline = flow.y() + ROW_BASELINE;
        flow.text(
            MARGIN + CELL_PADDING,
            baseline,
            style,
            TOTAL_LABEL.to_string(),
        );
        let total = CellText::display(&Cell::Minutes(total_minutes));
        flow.text_right(PAGE_WIDTH - MARGIN - CELL_PADDING, baseline, style, total);
        flow.advance(ROW_HEIGHT);
    }

    /// Value and week labels: small, regular, muted.
    fn label() -> TextStyle {
        TextStyle {
            size: SMALL_SIZE,
            weight: FontWeight::Regular,
            ink: Ink::Muted,
        }
    }
}
