use crate::constants::{COLUMN_ITEM, COLUMN_VALUE, ITEM_PRINT_WIDTH, VALUE_PRINT_WIDTH};
use crate::types::{Align, Cell, Column, Row, RowStyle, Table};

/// Builds the two-column `Item` / `Value` tables and their rows.
pub struct ItemTable;

impl ItemTable {
    pub fn of(rows: Vec<Row>) -> Table {
        Table {
            columns: vec![
                Self::column(COLUMN_ITEM, Align::Left, ITEM_PRINT_WIDTH),
                Self::column(COLUMN_VALUE, Align::Right, VALUE_PRINT_WIDTH),
            ],
            rows,
        }
    }

    pub fn row(label: &str, value: Cell) -> Row {
        Self::styled(label, value, RowStyle::Normal)
    }

    pub fn strong(label: &str, value: Cell) -> Row {
        Self::styled(label, value, RowStyle::Strong)
    }

    pub fn due(label: &str, value: Cell) -> Row {
        Self::styled(label, value, RowStyle::Due)
    }

    pub fn text(label: &str, value: impl Into<String>) -> Row {
        Self::row(label, Cell::Text(value.into()))
    }

    fn styled(label: &str, value: Cell, style: RowStyle) -> Row {
        Row {
            cells: vec![Cell::Text(label.to_string()), value],
            style,
        }
    }

    fn column(header: &str, align: Align, width: u8) -> Column {
        Column {
            header: header.to_string(),
            align,
            print_width: Some(width),
        }
    }
}
