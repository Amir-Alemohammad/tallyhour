use chrono::{Duration, NaiveDate};
use tallyhour_core::constants::{DATE_FORMAT, DAYS_PER_WEEK};
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::labels::DateLabels;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;

use super::{CalendarBlockMapper, CalendarWindow, ColumnLayout, EntryViewMapper};
use crate::types::{CalendarBlockView, CalendarDayView, CalendarWeekView};

/// Lays a week of entries out as seven calendar day columns.
pub struct CalendarWeekMapper<'a> {
    blocks: CalendarBlockMapper<'a>,
    zone: &'a dyn LocalZone,
    today: NaiveDate,
    now_ms: i64,
}

impl<'a> CalendarWeekMapper<'a> {
    pub fn new(
        mapper: &'a EntryViewMapper<'a>,
        zone: &'a dyn LocalZone,
        today: NaiveDate,
        now_ms: i64,
    ) -> Self {
        CalendarWeekMapper {
            blocks: CalendarBlockMapper::new(mapper, zone),
            zone,
            today,
            now_ms,
        }
    }

    /// The week `period` (Monday to Sunday, built by the caller); entries that start
    /// outside it are ignored.
    pub fn map(&self, offset: i32, period: &Period, entries: &[TimeEntry]) -> CalendarWeekView {
        CalendarWeekView {
            offset,
            label: period.label(),
            window_minutes: CalendarWindow::minutes(),
            hours: CalendarWindow::hours(),
            days: (0..DAYS_PER_WEEK)
                .map(|n| self.day(period.start + Duration::days(n), entries))
                .collect(),
            as_of_utc_ms: self.now_ms,
        }
    }

    fn day(&self, date: NaiveDate, entries: &[TimeEntry]) -> CalendarDayView {
        let mut own: Vec<&TimeEntry> = entries
            .iter()
            .filter(|entry| self.zone.local(entry.start_utc_ms).date() == date)
            .collect();
        own.sort_by_key(|entry| (entry.start_utc_ms, entry.id));
        let finished: i64 = own.iter().filter_map(|entry| entry.minutes()).sum();
        CalendarDayView {
            date: date.format(DATE_FORMAT).to_string(),
            label: DateLabels::weekday_number(date),
            long_label: DateLabels::weekday_day(date),
            today: date == self.today,
            finished_minutes: finished,
            total_label: DurationFormat::hm(finished),
            blocks: self.layout(date, &own),
        }
    }

    fn layout(&self, date: NaiveDate, entries: &[&TimeEntry]) -> Vec<CalendarBlockView> {
        let mut blocks: Vec<CalendarBlockView> = entries
            .iter()
            .map(|entry| self.blocks.block(entry, date, self.now_ms))
            .collect();
        let extents: Vec<(i64, i64)> = blocks.iter().map(|b| (b.top, b.top + b.height)).collect();
        for (block, slot) in blocks.iter_mut().zip(ColumnLayout::assign(&extents)) {
            block.column = slot.column;
            block.columns = slot.columns;
        }
        blocks.sort_by_key(|block| (block.top, block.column));
        blocks
    }
}
