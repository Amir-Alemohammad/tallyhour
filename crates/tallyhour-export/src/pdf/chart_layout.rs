use crate::cell_text::CellText;
use crate::constants::{
    BODY_SIZE, CELL_PADDING, CHART_BAR_AREA, CHART_BAR_MAX_WIDTH, CHART_BAR_SHARE, CHART_HEIGHT,
    CHART_LABEL_GAP, CHART_LABEL_LINE, CHART_LABEL_SIDE_GAP, CHART_VALUE_GAP, CONTENT_WIDTH,
    MARGIN, PAGE_WIDTH, ROW_BASELINE, ROW_HEIGHT, SMALL_SIZE, TOTAL_LABEL,
};
use crate::pdf::{ChartLabel, PageFlow};
use crate::types::{Cell, ChartSlot, FontWeight, Ink, TextStyle, WeekBar, WeekChart};

/// Places the weekly bar chart: bars in equal slots across the content width, the value above
/// each bar, the week label under the base line and a total line below. Never split across pages.
pub struct ChartLayout;

impl ChartLayout {
    pub fn place(flow: &mut PageFlow, chart: &WeekChart) {
        flow.ensure(CHART_HEIGHT);
        let base = flow.y() + SMALL_SIZE + CHART_VALUE_GAP + CHART_BAR_AREA;
        let width = CONTENT_WIDTH / chart.bars.len() as f32;
        let tallest = chart.tallest();
        for (index, bar) in chart.bars.iter().enumerate() {
            let slot = ChartSlot {
                center: MARGIN + width * (index as f32 + 0.5),
                width,
                base,
            };
            Self::bar(flow, bar, tallest, slot);
        }
        flow.rule(MARGIN, PAGE_WIDTH - MARGIN, base, Ink::Rule);
        flow.advance(CHART_HEIGHT - ROW_HEIGHT);
        Self::total_line(flow, chart.total_minutes);
    }

    /// The bar of one week with its value above and its label below; no bar for a zero week.
    fn bar(flow: &mut PageFlow, bar: &WeekBar, tallest: i64, slot: ChartSlot) {
        let style = Self::label();
        let height = if tallest > 0 {
            CHART_BAR_AREA * bar.minutes as f32 / tallest as f32
        } else {
            0.0
        };
        if height > 0.0 {
            let width = (slot.width * CHART_BAR_SHARE).min(CHART_BAR_MAX_WIDTH);
            let left = slot.center - width / 2.0;
            flow.fill_box(left, slot.base - height, width, height, Ink::Bar);
        }
        let value = CellText::printed_cell(&Cell::Minutes(bar.minutes));
        let value_baseline = slot.base - height - CHART_VALUE_GAP;
        flow.text_centered(slot.center, value_baseline, style, value);
        let room = slot.width - 2.0 * CHART_LABEL_SIDE_GAP;
        let lines = ChartLabel::lines(flow.fonts(), &bar.label, style, room);
        for (index, line) in lines.into_iter().enumerate() {
            let baseline = slot.base + CHART_LABEL_GAP + CHART_LABEL_LINE * index as f32;
            flow.text_centered(slot.center, baseline, style, line);
        }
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
        let total = CellText::printed_cell(&Cell::Minutes(total_minutes));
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
