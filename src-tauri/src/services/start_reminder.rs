use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Weekday};
use tallyhour_core::types::TrackingSettings;

use crate::constants::REMINDER_WINDOW_MINUTES;

/// Decides when to remind the user to start tracking: once per weekday, from the reminder
/// time until two hours later (so a late wake or launch still reminds).
///
/// Pure: the local time is injected. The handled date lives in memory only, so after a
/// restart inside the window the reminder shows again, but only if no timer runs then.
#[derive(Debug, Default)]
pub struct StartReminder {
    handled: Option<NaiveDate>,
}

impl StartReminder {
    /// True when the reminder should show now. Inside the window the date is marked handled
    /// whether or not a timer runs, so stopping a timer later that day does not remind.
    pub fn due(
        &mut self,
        local_now: NaiveDateTime,
        tracking: &TrackingSettings,
        running: bool,
    ) -> bool {
        let date = local_now.date();
        if !tracking.start_reminder
            || Self::is_weekend(date)
            || self.handled == Some(date)
            || !Self::in_window(local_now, tracking)
        {
            return false;
        }
        self.handled = Some(date);
        !running
    }

    fn is_weekend(date: NaiveDate) -> bool {
        matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
    }

    fn in_window(local_now: NaiveDateTime, tracking: &TrackingSettings) -> bool {
        let since_reminder = local_now
            .time()
            .signed_duration_since(tracking.reminder_time);
        since_reminder >= Duration::zero()
            && since_reminder < Duration::minutes(REMINDER_WINDOW_MINUTES)
    }
}
