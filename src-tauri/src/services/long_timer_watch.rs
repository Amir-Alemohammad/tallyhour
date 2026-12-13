use tallyhour_core::constants::MILLIS_PER_HOUR;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::TrackingSettings;

use crate::types::EntryView;

/// Decides when to warn that a timer has run too long: once per entry.
///
/// Pure: the time is injected. The warned entry lives in memory only, so a restart warns
/// again for an entry already over the limit.
#[derive(Debug, Default)]
pub struct LongTimerWatch {
    /// The entry already warned about: its id and start, as ids are reused after a discard.
    warned: Option<(i64, i64)>,
}

impl LongTimerWatch {
    /// The elapsed whole minutes when the warning is due now, else `None`.
    pub fn due(
        &mut self,
        now_ms: i64,
        running: Option<&EntryView>,
        tracking: &TrackingSettings,
    ) -> Option<i64> {
        let entry = running.filter(|_| tracking.long_timer_warning)?;
        let key = (entry.id, entry.start_utc_ms);
        let elapsed_ms = now_ms - entry.start_utc_ms;
        if self.warned == Some(key)
            || elapsed_ms < i64::from(tracking.long_timer_hours) * MILLIS_PER_HOUR
        {
            return None;
        }
        self.warned = Some(key);
        Some(DurationFormat::minutes_of(elapsed_ms))
    }
}
