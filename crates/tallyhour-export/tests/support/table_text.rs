use tallyhour_export::cell_text::CellText;
use tallyhour_export::types::{Row, Section, Table};

/// Tables and rows as the display text of their cells.
pub struct TableText;

impl TableText {
    pub fn display(table: &Table) -> Vec<Vec<String>> {
        Self::display_rows(&table.rows)
    }

    pub fn display_rows(rows: &[Row]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|row| row.cells.iter().map(CellText::display).collect())
            .collect()
    }

    pub fn plain(table: &Table) -> Vec<Vec<String>> {
        table
            .rows
            .iter()
            .map(|row| row.cells.iter().map(CellText::plain).collect())
            .collect()
    }

    /// The first cell of every row: the labels of an item table.
    pub fn labels(section: &Section) -> Vec<String> {
        section
            .table
            .rows
            .iter()
            .map(|row| CellText::display(&row.cells[0]))
            .collect()
    }

    pub fn headers(table: &Table) -> Vec<String> {
        table.columns.iter().map(|c| c.header.clone()).collect()
    }
}
