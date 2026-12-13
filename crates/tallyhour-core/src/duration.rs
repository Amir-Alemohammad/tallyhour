use crate::constants::MINUTES_PER_HOUR;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct DurationParts {
    pub hours: i64,
    pub minutes: i64,
}

pub struct DurationFormat;

impl DurationFormat {
    /// Formats whole minutes as `H:MM`. Negative values clamp to zero.
    pub fn hm(minutes: i64) -> String {
        let parts = Self::parts(minutes);
        format!("{}:{:02}", parts.hours, parts.minutes)
    }

    /// Splits whole minutes into hours and remaining minutes. Negative values clamp to zero.
    pub fn parts(minutes: i64) -> DurationParts {
        let total = minutes.max(0);
        DurationParts {
            hours: total / MINUTES_PER_HOUR,
            minutes: total % MINUTES_PER_HOUR,
        }
    }
}
