use crate::cell_text::CellText;
use crate::constants::{
    BODY_SIZE, CELL_PADDING, CONTENT_WIDTH, DUE_BASELINE, DUE_ROW_HEIGHT, DUE_RULE_WIDTH, DUE_SIZE,
    HEADER_KEEP_HEIGHT, MARGIN, PAGE_WIDTH, PERCENT, ROW_BASELINE, ROW_HEIGHT, SMALL_SIZE,
};
use crate::pdf::{PageFlow, TextFit};
use crate::types::{Align, CellTone, Column, FontWeight, Ink, Row, RowStyle, Table, TextStyle};

/// Places a printed table row by row, breaking pages and repeating the header row.
pub struct TableLayout;

impl TableLayout {
    pub fn place(flow: &mut PageFlow, table: &Table, header: bool) {
        let spans = Self::spans(&table.columns);
        if header {
            Self::header(flow, &table.columns, &spans);
        }
        for (index, row) in table.rows.iter().enumerate() {
            let height = Self::height(row);
            if flow.ensure(height) && header {
                Self::header(flow, &table.columns, &spans);
            }
            let rule_below = Self::rule_below(table, index);
            Self::row(flow, &table.columns, &spans, row, rule_below);
        }
    }

    fn height(row: &Row) -> f32 {
        if row.style == RowStyle::Due {
            DUE_ROW_HEIGHT
        } else {
            ROW_HEIGHT
        }
    }

    /// A rule sits under every row but the last; the Due row's own thick rule replaces the one above it.
    fn rule_below(table: &Table, index: usize) -> bool {
        table
            .rows
            .get(index + 1)
            .is_some_and(|next| next.style != RowStyle::Due)
    }

    /// Left edge and width of each column, from its print width in percent of the content width.
    fn spans(columns: &[Column]) -> Vec<(f32, f32)> {
        let mut left = MARGIN;
        columns
            .iter()
            .map(|column| {
                let width = CONTENT_WIDTH * f32::from(column.print_width.unwrap_or(0)) / PERCENT;
                let span = (left, width);
                left += width;
                span
            })
            .collect()
    }

    /// The column headers, small uppercase Muted with a rule below, kept on a page with the first row.
    fn header(flow: &mut PageFlow, columns: &[Column], spans: &[(f32, f32)]) {
        flow.ensure(HEADER_KEEP_HEIGHT);
        let style = TextStyle {
            size: SMALL_SIZE,
            weight: FontWeight::Bold,
            ink: Ink::Muted,
        };
        for (column, span) in columns.iter().zip(spans) {
            let text = column.header.to_uppercase();
            Self::cell(flow, &text, style, *span, column.align, ROW_BASELINE);
        }
        let below = flow.y() + ROW_HEIGHT;
        flow.rule(MARGIN, PAGE_WIDTH - MARGIN, below, Ink::Rule);
        flow.advance(ROW_HEIGHT);
    }

    /// One row; a faint rule under it when `rule_below`. The Due row has a thick rule on top.
    fn row(
        flow: &mut PageFlow,
        columns: &[Column],
        spans: &[(f32, f32)],
        row: &Row,
        rule_below: bool,
    ) {
        let due = row.style == RowStyle::Due;
        if due {
            let top = flow.y();
            flow.thick_rule(
                MARGIN,
                PAGE_WIDTH - MARGIN,
                top,
                Ink::Strong,
                DUE_RULE_WIDTH,
            );
        }
        let weight = match row.style {
            RowStyle::Normal => FontWeight::Regular,
            RowStyle::Strong | RowStyle::Total | RowStyle::Due => FontWeight::Bold,
        };
        let baseline = if due { DUE_BASELINE } else { ROW_BASELINE };
        for ((column, span), cell) in columns.iter().zip(spans).zip(&row.cells) {
            let mut style = Self::style(weight, Self::ink(CellTone::of(cell)));
            if due && column.align == Align::Right {
                style.size = DUE_SIZE;
            }
            let text = CellText::printed(row, cell);
            Self::cell(flow, &text, style, *span, column.align, baseline);
        }
        let height = Self::height(row);
        if rule_below {
            let below = flow.y() + height;
            flow.rule(MARGIN, PAGE_WIDTH - MARGIN, below, Ink::Rule);
        }
        flow.advance(height);
    }

    fn ink(tone: CellTone) -> Ink {
        match tone {
            CellTone::Plain => Ink::Text,
            CellTone::Extra => Ink::Extra,
            CellTone::Missing => Ink::Missing,
        }
    }

    /// One cell cut to its column minus padding; right-aligned text ends at the padding.
    fn cell(
        flow: &mut PageFlow,
        text: &str,
        style: TextStyle,
        span: (f32, f32),
        align: Align,
        baseline: f32,
    ) {
        let (left, width) = span;
        if width <= 0.0 || text.is_empty() {
            return;
        }
        let fitted = TextFit::fit(
            flow.fonts(),
            text,
            style.size,
            style.weight,
            width - 2.0 * CELL_PADDING,
        );
        let baseline = flow.y() + baseline;
        match align {
            Align::Left => flow.text(left + CELL_PADDING, baseline, style, fitted),
            Align::Right => flow.text_right(left + width - CELL_PADDING, baseline, style, fitted),
        }
    }

    fn style(weight: FontWeight, ink: Ink) -> TextStyle {
        TextStyle {
            size: BODY_SIZE,
            weight,
            ink,
        }
    }
}
