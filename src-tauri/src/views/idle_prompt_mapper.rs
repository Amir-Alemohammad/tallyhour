use tallyhour_core::constants::TIME_FORMAT;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::labels::DateLabels;
use tallyhour_core::zone::LocalZone;

use crate::constants::{AWAY_HOURS_UNIT, AWAY_MINUTES_UNIT};
use crate::types::{EntryView, IdlePeriod, IdlePromptView};

/// Builds the idle dialog's view of an away period.
pub struct IdlePromptMapper;

impl IdlePromptMapper {
    pub fn view(
        prompt_id: i64,
        period: &IdlePeriod,
        running: &EntryView,
        zone: &dyn LocalZone,
    ) -> IdlePromptView {
        let away_minutes = DurationFormat::minutes_of(period.length_ms());
        IdlePromptView {
            prompt_id,
            entry_id: period.entry.id,
            entry_start_ms: period.entry.start_ms,
            away_minutes,
            away_label: Self::away_label(away_minutes),
            since_label: Self::since_label(period, zone),
            project_name: running.project_name.clone(),
        }
    }

    /// `12 min` under an hour, `2 h` on a whole hour, else `1 h 30 min`.
    fn away_label(minutes: i64) -> String {
        let parts = DurationFormat::parts(minutes);
        match (parts.hours, parts.minutes) {
            (0, minutes) => format!("{minutes}{AWAY_MINUTES_UNIT}"),
            (hours, 0) => format!("{hours}{AWAY_HOURS_UNIT}"),
            (hours, minutes) => format!("{hours}{AWAY_HOURS_UNIT} {minutes}{AWAY_MINUTES_UNIT}"),
        }
    }

    /// The local time the user left, with its day when that is not the day of the return.
    fn since_label(period: &IdlePeriod, zone: &dyn LocalZone) -> String {
        let since = zone.local(period.since_ms);
        let time = since.format(TIME_FORMAT).to_string();
        if since.date() == zone.local(period.back_ms).date() {
            time
        } else {
            format!("{} {time}", DateLabels::weekday_day(since.date()))
        }
    }
}
