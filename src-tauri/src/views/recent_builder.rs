use std::collections::BTreeMap;

use chrono::{Days, NaiveDate};
use tallyhour_core::constants::DATE_FORMAT;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::labels::DateLabels;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::zone::LocalZone;

use super::EntryViewMapper;
use crate::constants::TODAY_PREFIX;
use crate::types::{DayGroupView, EntryView, RecentEntries};

/// Groups finished entries into per-day lists for the recent-entries view.
pub struct RecentEntriesBuilder;

impl RecentEntriesBuilder {
    /// Keeps finished entries whose local start date is within the last
    /// `day_count` days (today included), newest day and entry first.
    pub fn build(
        entries: &[TimeEntry],
        mapper: &EntryViewMapper,
        zone: &dyn LocalZone,
        today: NaiveDate,
        day_count: u32,
        has_more: bool,
    ) -> RecentEntries {
        let first_day = Self::first_day(today, day_count);
        let mut by_day: BTreeMap<NaiveDate, Vec<&TimeEntry>> = BTreeMap::new();
        for entry in entries.iter().filter(|e| e.end_utc_ms.is_some()) {
            let date = zone.local(entry.start_utc_ms).date();
            if (first_day..=today).contains(&date) {
                by_day.entry(date).or_default().push(entry);
            }
        }
        let days = by_day
            .into_iter()
            .rev()
            .map(|(date, day)| Self::group(date, day, mapper, today))
            .collect();
        RecentEntries {
            days,
            day_count,
            has_more,
        }
    }

    fn first_day(today: NaiveDate, day_count: u32) -> NaiveDate {
        let back = Days::new(u64::from(day_count.saturating_sub(1)));
        today.checked_sub_days(back).unwrap_or(NaiveDate::MIN)
    }

    fn group(
        date: NaiveDate,
        mut day: Vec<&TimeEntry>,
        mapper: &EntryViewMapper,
        today: NaiveDate,
    ) -> DayGroupView {
        day.sort_by_key(|entry| std::cmp::Reverse(entry.start_utc_ms));
        let entries: Vec<EntryView> = day.into_iter().map(|e| mapper.map(e)).collect();
        let total_minutes = entries.iter().filter_map(|e| e.minutes).sum();
        DayGroupView {
            date: date.format(DATE_FORMAT).to_string(),
            label: Self::label(date, today),
            total_minutes,
            total_label: DurationFormat::hm(total_minutes),
            entries,
        }
    }

    fn label(date: NaiveDate, today: NaiveDate) -> String {
        let label = DateLabels::weekday_day(date);
        if date == today {
            format!("{TODAY_PREFIX}{label}")
        } else {
            label
        }
    }
}
