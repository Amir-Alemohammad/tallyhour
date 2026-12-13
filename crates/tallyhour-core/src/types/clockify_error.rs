use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ClockifyError {
    #[error("The file is not UTF-8 text. Export it from Clockify again.")]
    NotUtf8,
    #[error("Not a Clockify Detailed report CSV (missing column {0})")]
    MissingColumn(&'static str),
    #[error("That file has no rows")]
    NoRows,
    #[error("The dates in this file use more than one order")]
    MixedDateOrders,
    #[error("That file could not be read as CSV")]
    Unreadable,
}
