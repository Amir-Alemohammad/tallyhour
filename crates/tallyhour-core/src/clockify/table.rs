use std::collections::HashMap;

use csv::{ErrorKind, ReaderBuilder, StringRecord};

use super::lines::LineCounter;
use crate::constants::UTF8_BOM;
use crate::types::clockify::{ClockifyColumn, ClockifyRecord, ClockifyTable};
use crate::types::clockify_error::ClockifyError;

/// Where each known column sits in the header row.
struct ColumnIndex(HashMap<ClockifyColumn, usize>);

impl ColumnIndex {
    fn from_header(header: &StringRecord) -> Result<Self, ClockifyError> {
        let mut found = HashMap::new();
        for column in ClockifyColumn::ALL {
            let position = header
                .iter()
                .position(|name| name.trim().eq_ignore_ascii_case(column.header()));
            match position {
                Some(index) => {
                    found.insert(column, index);
                }
                None if column.required() => {
                    return Err(ClockifyError::MissingColumn(column.header()));
                }
                None => {}
            }
        }
        Ok(Self(found))
    }

    fn cell(&self, row: &StringRecord, column: ClockifyColumn) -> String {
        self.0
            .get(&column)
            .and_then(|index| row.get(*index))
            .unwrap_or("")
            .trim()
            .to_string()
    }

    fn record(&self, row: &StringRecord, line: u64) -> ClockifyRecord {
        ClockifyRecord {
            line,
            project: self.cell(row, ClockifyColumn::Project),
            description: self.cell(row, ClockifyColumn::Description),
            tags: self.cell(row, ClockifyColumn::Tags),
            billable: self.cell(row, ClockifyColumn::Billable),
            start_date: self.cell(row, ClockifyColumn::StartDate),
            start_time: self.cell(row, ClockifyColumn::StartTime),
            end_date: self.cell(row, ClockifyColumn::EndDate),
            end_time: self.cell(row, ClockifyColumn::EndTime),
        }
    }
}

impl ClockifyTable {
    pub fn read(bytes: &[u8]) -> Result<ClockifyTable, ClockifyError> {
        let bytes = bytes.strip_prefix(&UTF8_BOM).unwrap_or(bytes);
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Err(ClockifyError::NoRows);
        }
        let mut reader = ReaderBuilder::new()
            .flexible(true)
            .has_headers(true)
            .from_reader(bytes);
        let columns = ColumnIndex::from_header(reader.headers().map_err(Self::read_error)?)?;
        let mut lines = LineCounter::new(bytes);
        let mut records = Vec::new();
        for row in reader.records() {
            let row = row.map_err(Self::read_error)?;
            if row.iter().all(|cell| cell.trim().is_empty()) {
                continue;
            }
            let line = lines.line_at(row.position().map_or(0, csv::Position::byte));
            records.push(columns.record(&row, line));
        }
        if records.is_empty() {
            return Err(ClockifyError::NoRows);
        }
        Ok(ClockifyTable { records })
    }

    fn read_error(error: csv::Error) -> ClockifyError {
        match error.kind() {
            ErrorKind::Utf8 { .. } => ClockifyError::NotUtf8,
            _ => ClockifyError::Unreadable,
        }
    }
}
