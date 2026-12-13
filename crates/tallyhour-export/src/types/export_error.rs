use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExportError {
    #[error("CSV export failed: {0}")]
    Csv(String),
    #[error("JSON export failed: {0}")]
    Json(String),
    #[error("Excel export failed: {0}")]
    Xlsx(String),
    #[error("PDF export failed: {0}")]
    Pdf(String),
}
