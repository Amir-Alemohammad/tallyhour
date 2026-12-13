/// `Total` rows are skipped in CSV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStyle {
    Normal,
    Strong,
    Total,
}
