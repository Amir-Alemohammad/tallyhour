/// `Total` rows are skipped in CSV; `Due` (the salary due row) is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStyle {
    Normal,
    Strong,
    Total,
    Due,
}
