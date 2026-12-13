use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

use super::values::ClockifyValues;
use crate::types::clockify::{
    ClockStyle, ClockifyRecord, ClockifyTable, DateOrder, ImportRow, RowsRead, SkipReason,
    SkippedRow,
};
use crate::zone::LocalZone;

/// Turns the records of a file into UTC rows, read in one date order and local zone.
pub struct ClockifyRows<'a> {
    order: DateOrder,
    zone: &'a dyn LocalZone,
}

impl<'a> ClockifyRows<'a> {
    /// Each record gives a row or one skip; rows and skips keep file order.
    pub fn read(table: &ClockifyTable, order: DateOrder, zone: &'a dyn LocalZone) -> RowsRead {
        let reader = ClockifyRows { order, zone };
        let mut rows = Vec::new();
        let mut skipped = Vec::new();
        for record in &table.records {
            match reader.row(record) {
                Ok(row) => rows.push(row),
                Err(reason) => skipped.push(SkippedRow {
                    line: record.line,
                    reason,
                }),
            }
        }
        RowsRead {
            rows,
            skipped,
            clock: Self::clock(table),
            row_count: table.records.len(),
        }
    }

    /// The checks run in a fixed order, so a row with several faults reports the
    /// first: `NoEnd`, `BadDate`, `BadTime`, `BadBillable`, `SkippedLocalTime`,
    /// `AmbiguousLocalTime`, `EndNotAfterStart`.
    fn row(&self, record: &ClockifyRecord) -> Result<ImportRow, SkipReason> {
        if record.end_date.is_empty() || record.end_time.is_empty() {
            return Err(SkipReason::NoEnd);
        }
        let start_date = self.date(&record.start_date)?;
        let end_date = self.date(&record.end_date)?;
        let start_time = Self::time(&record.start_time)?;
        let end_time = Self::time(&record.end_time)?;
        let billable = ClockifyValues::billable(&record.billable).ok_or(SkipReason::BadBillable)?;
        let start = start_date.and_time(start_time);
        let end = end_date.and_time(end_time);
        let start_utc_ms = self.utc_ms(start)?;
        let end_utc_ms = self.utc_ms(end)?;
        self.no_end_repeated(start, end)?;
        if end_utc_ms <= start_utc_ms {
            return Err(SkipReason::EndNotAfterStart);
        }
        Ok(ImportRow {
            line: record.line,
            project: Some(record.project.clone()).filter(|name| !name.is_empty()),
            description: record.description.clone(),
            tags: ClockifyValues::tags(&record.tags),
            billable,
            start_utc_ms,
            end_utc_ms,
            start_date,
        })
    }

    fn date(&self, text: &str) -> Result<NaiveDate, SkipReason> {
        ClockifyValues::date(text, self.order).ok_or(SkipReason::BadDate)
    }

    fn time(text: &str) -> Result<NaiveTime, SkipReason> {
        ClockifyValues::time(text)
            .map(|(time, _)| time)
            .ok_or(SkipReason::BadTime)
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Result<i64, SkipReason> {
        self.zone.utc_ms(local).ok_or(SkipReason::SkippedLocalTime)
    }

    /// An end in a repeated hour names two instants. Even with both ends there,
    /// they may fall in different passes, so the length could be an hour off
    /// unnoticed; the row is skipped and reported instead (ruling R20).
    fn no_end_repeated(&self, start: NaiveDateTime, end: NaiveDateTime) -> Result<(), SkipReason> {
        if self.zone.is_ambiguous(start) || self.zone.is_ambiguous(end) {
            Err(SkipReason::AmbiguousLocalTime)
        } else {
            Ok(())
        }
    }

    /// `H12` if any readable time in the file has AM/PM.
    fn clock(table: &ClockifyTable) -> ClockStyle {
        let any_h12 = table
            .records
            .iter()
            .flat_map(|record| [&record.start_time, &record.end_time])
            .filter_map(|text| ClockifyValues::time(text))
            .any(|(_, style)| style == ClockStyle::H12);
        if any_h12 {
            ClockStyle::H12
        } else {
            ClockStyle::H24
        }
    }
}

impl RowsRead {
    /// `(earliest start, latest start + 1)`: the half-open UTC range the store
    /// searches for entries that already exist. `None` without rows.
    pub fn utc_range(&self) -> Option<(i64, i64)> {
        let starts = self.rows.iter().map(|row| row.start_utc_ms);
        Some((starts.clone().min()?, starts.max()? + 1))
    }
}
