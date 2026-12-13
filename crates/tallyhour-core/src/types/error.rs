use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("period end is before its start")]
    InvalidPeriod,
    #[error("invalid settings: {0}")]
    InvalidSettings(String),
    #[error("invalid year-month: {0}")]
    InvalidYearMonth(String),
    #[error("arithmetic overflow or division by zero")]
    ArithmeticOverflow,
    #[error("{0}")]
    InvalidSpan(String),
}
