use super::Align;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub header: String,
    pub align: Align,
    /// Width in percent of the printed table; `None` when the column is not printed.
    pub print_width: Option<u8>,
}

impl Column {
    pub fn printed(header: &str, align: Align, width: u8) -> Column {
        Column {
            header: header.to_string(),
            align,
            print_width: Some(width),
        }
    }

    pub fn hidden(header: &str, align: Align) -> Column {
        Column {
            header: header.to_string(),
            align,
            print_width: None,
        }
    }
}
