use crate::types::{ExportError, StatementInput};
use crate::writers::JsonDocument;

/// Pretty-printed JSON, schema 1.
pub struct JsonWriter;

impl JsonWriter {
    pub fn write(input: &StatementInput) -> Result<Vec<u8>, ExportError> {
        serde_json::to_vec_pretty(&JsonDocument::of(input))
            .map_err(|error| ExportError::Json(error.to_string()))
    }
}
