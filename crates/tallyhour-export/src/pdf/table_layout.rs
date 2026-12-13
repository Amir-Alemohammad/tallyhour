use crate::cell_text::CellText;
use crate::constants::{
    BODY_SIZE, CELL_PADDING, CONTENT_WIDTH, HEADER_KEEP_HEIGHT, MARGIN, PAGE_WIDTH, PERCENT,
    ROW_BASELINE, ROW_HEIGHT,
};
use crate::pdf::{PageFlow, TextFit};
use crate::types::{Align, Cell, Column, FontWeight, Ink, Row, RowStyle, Table, TextStyle};

/// Places a printed table row by row, breaking pages and repeating the header row.
pub struct TableLayout;

impl TableLayout {
    pub fn place(flow: &mut PageFlow, table: &Table, header: bool) {
        let spans = Self::spans(&table.columns);
        if header {
            Self::header(flow, &table.columns, &spans);
        }
        for row in &table.rows {
            if flow.ensure(ROW_HEIGHT) && header {
                Self::header(flow, &table.columns, &spans);
            }
            Self::row(flow, &table.columns, &spans, row);
        }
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

    /// The column headers, Bold and Muted with a rule below, kept on a page with the first row.
    fn header(flow: &mut PageFlow, columns: &[Column], spans: &[(f32, f32)]) {
        flow.ensure(HEADER_KEEP_HEIGHT);
        let style = Self::style(FontWeight::Bold, Ink::Muted);
        for (column, span) in columns.iter().zip(spans) {
            Self::cell(flow, &column.header, style, *span, column.align);
        }
        let below = flow.y() + ROW_HEIGHT;
        flow.rule(MARGIN, PAGE_WIDTH - MARGIN, below, Ink::Rule);
        flow.advance(ROW_HEIGHT);
    }

    fn row(flow: &mut PageFlow, columns: &[Column], spans: &[(f32, f32)], row: &Row) {
        let weight = match row.style {
            RowStyle::Normal => FontWeight::Regular,
            RowStyle::Strong | RowStyle::Total => FontWeight::Bold,
        };
        if row.style == RowStyle::Total {
            let above = flow.y();
            flow.rule(MARGIN, PAGE_WIDTH - MARGIN, above, Ink::Rule);
        }
        let style = Self::style(weight, Ink::Text);
        for ((column, span), cell) in columns.iter().zip(spans).zip(&row.cells) {
            if !Self::is_filler(row, cell) {
                Self::cell(flow, &CellText::display(cell), style, *span, column.align);
            }
        }
        flow.advance(ROW_HEIGHT);
    }

    /// An empty cell of a total row only pads it; elsewhere an empty text prints as `—`.
    fn is_filler(row: &Row, cell: &Cell) -> bool {
        row.style == RowStyle::Total && matches!(cell, Cell::Text(text) if text.is_empty())
    }

    /// One cell cut to its column minus padding; right-aligned text ends at the padding.
    fn cell(flow: &mut PageFlow, text: &str, style: TextStyle, span: (f32, f32), align: Align) {
        let (left, width) = span;
        if width <= 0.0 {
            return;
        }
        let fitted = TextFit::fit(
            flow.fonts(),
            text,
            style.size,
            style.weight,
            width - 2.0 * CELL_PADDING,
        );
        let baseline = flow.y() + ROW_BASELINE;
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
