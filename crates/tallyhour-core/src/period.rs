use chrono::{Datelike, Duration, NaiveDate};

use crate::calendar::WorkCalendar;
use crate::constants::{LAST_DAYS_PRESET_LENGTH, MONTH_ABBREVIATIONS, PERIOD_LABEL_SEPARATOR};
use crate::types::{Period, PresetKind, YearMonth};

const DAYS_PER_WEEK: i64 = 7;

pub struct PeriodPresets;

impl PeriodPresets {
    pub fn all() -> [PresetKind; 9] {
        [
            PresetKind::Today,
            PresetKind::Yesterday,
            PresetKind::ThisWeek,
            PresetKind::LastWeek,
            PresetKind::ThisMonth,
            PresetKind::LastMonth,
            PresetKind::Last30Days,
            PresetKind::ThisYear,
            PresetKind::LastYear,
        ]
    }

    pub fn resolve(kind: PresetKind, today: NaiveDate) -> Period {
        match kind {
            PresetKind::Today => Self::span(today, today),
            PresetKind::Yesterday => {
                let yesterday = today - Duration::days(1);
                Self::span(yesterday, yesterday)
            }
            PresetKind::ThisWeek => Self::week_of(today),
            PresetKind::LastWeek => Self::week_of(today - Duration::days(DAYS_PER_WEEK)),
            PresetKind::ThisMonth => Self::month_of(YearMonth::of(today)),
            PresetKind::LastMonth => Self::month_of(YearMonth::of(today).plus_months(-1)),
            PresetKind::Last30Days => {
                Self::span(today - Duration::days(LAST_DAYS_PRESET_LENGTH - 1), today)
            }
            PresetKind::ThisYear => Self::year(today.year()),
            PresetKind::LastYear => Self::year(today.year() - 1),
        }
    }

    fn span(start: NaiveDate, end: NaiveDate) -> Period {
        Period { start, end }
    }

    fn week_of(date: NaiveDate) -> Period {
        let monday = WorkCalendar::monday_of(date);
        Self::span(monday, monday + Duration::days(DAYS_PER_WEEK - 1))
    }

    fn month_of(month: YearMonth) -> Period {
        Self::span(month.first_day(), month.last_day())
    }

    fn year(year: i32) -> Period {
        Self::span(
            NaiveDate::from_ymd_opt(year, 1, 1).expect("valid year start"),
            NaiveDate::from_ymd_opt(year, 12, 31).expect("valid year end"),
        )
    }
}

impl Period {
    /// Moves the period by its own length: whole months by month count, anything else by days.
    pub fn shift(&self, direction: i32) -> Period {
        if self.is_whole_months() {
            let step = self.months().len() as i32 * direction;
            let first = YearMonth::of(self.start).plus_months(step);
            let last = YearMonth::of(self.end).plus_months(step);
            return Period {
                start: first.first_day(),
                end: last.last_day(),
            };
        }
        let step = Duration::days(self.days() * i64::from(direction));
        Period {
            start: self.start + step,
            end: self.end + step,
        }
    }

    /// Human label such as `Nov 1 – Nov 30, 2026`.
    pub fn label(&self) -> String {
        if self.start == self.end {
            return Self::full_date(self.start);
        }
        if self.start.year() == self.end.year() {
            return format!(
                "{}{}{}",
                Self::month_day(self.start),
                PERIOD_LABEL_SEPARATOR,
                Self::full_date(self.end)
            );
        }
        format!(
            "{}{}{}",
            Self::full_date(self.start),
            PERIOD_LABEL_SEPARATOR,
            Self::full_date(self.end)
        )
    }

    fn is_whole_months(&self) -> bool {
        self.start.day() == 1 && self.end == YearMonth::of(self.end).last_day()
    }

    fn month_day(date: NaiveDate) -> String {
        format!(
            "{} {}",
            MONTH_ABBREVIATIONS[date.month0() as usize],
            date.day()
        )
    }

    fn full_date(date: NaiveDate) -> String {
        format!("{}, {}", Self::month_day(date), date.year())
    }
}
