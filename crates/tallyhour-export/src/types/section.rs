use super::{Row, SectionKind, Table, WeekChart};

#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub kind: SectionKind,
    pub sheet: String,
    pub print_title: Option<String>,
    pub print_header: bool,
    pub table: Table,
    /// A table laid out only for print; when absent the printed columns of `table` are used.
    pub print_table: Option<Table>,
    /// The weeks as a bar chart for the PDF and its preview; `print_table` stays for the writers
    /// and the periods too long to chart.
    pub print_chart: Option<WeekChart>,
}

impl Section {
    /// Whether the PDF prints this section. The pay settings appear only in the Excel, CSV and
    /// JSON exports.
    pub fn is_printed(&self) -> bool {
        self.kind != SectionKind::Settings
    }

    /// The table as printed: `print_table`, else `table` with only its columns that have a print width.
    pub fn printed(&self) -> Table {
        if let Some(table) = &self.print_table {
            return table.clone();
        }
        let kept: Vec<usize> = self
            .table
            .columns
            .iter()
            .enumerate()
            .filter(|(_, column)| column.print_width.is_some())
            .map(|(index, _)| index)
            .collect();
        Table {
            columns: Self::pick(&kept, &self.table.columns),
            rows: self
                .table
                .rows
                .iter()
                .map(|row| Row {
                    cells: Self::pick(&kept, &row.cells),
                    style: row.style,
                })
                .collect(),
        }
    }

    fn pick<T: Clone>(indexes: &[usize], items: &[T]) -> Vec<T> {
        indexes.iter().map(|&index| items[index].clone()).collect()
    }
}
