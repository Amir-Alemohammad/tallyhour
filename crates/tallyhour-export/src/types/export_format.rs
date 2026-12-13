use serde::{Deserialize, Serialize};

use crate::constants::{
    EXTENSION_CSV, EXTENSION_JSON, EXTENSION_PDF, EXTENSION_XLSX, LABEL_CSV, LABEL_JSON, LABEL_PDF,
    LABEL_XLSX,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Pdf,
    Xlsx,
    Csv,
    Json,
}

impl ExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Pdf => EXTENSION_PDF,
            ExportFormat::Xlsx => EXTENSION_XLSX,
            ExportFormat::Csv => EXTENSION_CSV,
            ExportFormat::Json => EXTENSION_JSON,
        }
    }

    /// The save dialog's filter name.
    pub fn label(&self) -> &'static str {
        match self {
            ExportFormat::Pdf => LABEL_PDF,
            ExportFormat::Xlsx => LABEL_XLSX,
            ExportFormat::Csv => LABEL_CSV,
            ExportFormat::Json => LABEL_JSON,
        }
    }
}
