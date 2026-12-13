use super::Align;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub header: String,
    pub align: Align,
    /// Width in percent of the printed table; `None` when the column is not printed.
    pub print_width: Option<u8>,
}
