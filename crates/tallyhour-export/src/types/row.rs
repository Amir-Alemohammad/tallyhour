use super::{Cell, RowStyle};

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub style: RowStyle,
}

impl Row {
    pub fn normal(cells: Vec<Cell>) -> Row {
        Row {
            cells,
            style: RowStyle::Normal,
        }
    }

    pub fn total(cells: Vec<Cell>) -> Row {
        Row {
            cells,
            style: RowStyle::Total,
        }
    }
}
