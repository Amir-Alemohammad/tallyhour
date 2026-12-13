use chrono::NaiveDate;
use tallyhour_core::constants::TIME_FORMAT;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::zone::LocalZone;

use super::{CalendarWindow, EntryViewMapper};
use crate::constants::{CALENDAR_RUNNING_END, CALENDAR_RUNNING_PREFIX, CALENDAR_TIME_SEPARATOR};
use crate::types::CalendarBlockView;

/// Places one entry as a block of a calendar day.
pub struct CalendarBlockMapper<'a> {
    mapper: &'a EntryViewMapper<'a>,
    zone: &'a dyn LocalZone,
}

impl<'a> CalendarBlockMapper<'a> {
    pub fn new(mapper: &'a EntryViewMapper<'a>, zone: &'a dyn LocalZone) -> Self {
        CalendarBlockMapper { mapper, zone }
    }

    /// The block of `entry` on `day`, its start day; a running entry ends at `now_ms`.
    /// Columns stay 0 of 1 until the week mapper lays the day out.
    pub fn block(&self, entry: &TimeEntry, day: NaiveDate, now_ms: i64) -> CalendarBlockView {
        let end_ms = entry
            .end_utc_ms
            .unwrap_or_else(|| now_ms.max(entry.start_utc_ms));
        let start = self.zone.local(entry.start_utc_ms);
        let end = self.zone.local(end_ms);
        let span = CalendarWindow::span(day, start, end);
        let view = self.mapper.map(entry);
        let running = entry.end_utc_ms.is_none();
        CalendarBlockView {
            label: Self::label(&view.description, &view.project_name),
            sub: Self::sub(
                start.format(TIME_FORMAT).to_string(),
                end.format(TIME_FORMAT).to_string(),
                running,
            ),
            top: span.top,
            height: span.height,
            column: 0,
            columns: 1,
            cut_top: span.cut_top,
            cut_bottom: span.cut_bottom,
            live: running.then(|| CalendarWindow::growth(&span)),
            entry: view,
        }
    }

    fn label(description: &str, project_name: &str) -> String {
        match description.trim() {
            "" => project_name.to_string(),
            text => text.to_string(),
        }
    }

    fn sub(from: String, to: String, running: bool) -> String {
        if running {
            format!(
                "{CALENDAR_RUNNING_PREFIX}{from}{CALENDAR_TIME_SEPARATOR}{CALENDAR_RUNNING_END}"
            )
        } else {
            format!("{from}{CALENDAR_TIME_SEPARATOR}{to}")
        }
    }
}
