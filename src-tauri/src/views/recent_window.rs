use chrono::{Days, NaiveDate};

/// The days a recent-entries view covers: `day_count` days ending today.
pub struct RecentWindow {
    pub first_day: NaiveDate,
    pub today: NaiveDate,
}

impl RecentWindow {
    pub fn new(today: NaiveDate, day_count: u32) -> RecentWindow {
        let back = Days::new(u64::from(day_count.saturating_sub(1)));
        RecentWindow {
            first_day: today.checked_sub_days(back).unwrap_or(NaiveDate::MIN),
            today,
        }
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        (self.first_day..=self.today).contains(&date)
    }
}
