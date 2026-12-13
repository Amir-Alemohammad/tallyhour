/// The words for one group-by: table column, running text and XLSX sheet name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupName {
    pub column: &'static str,
    pub noun: &'static str,
    pub sheet: &'static str,
}
