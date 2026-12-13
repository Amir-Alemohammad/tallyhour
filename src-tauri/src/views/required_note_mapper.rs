use tallyhour_core::labels::DateLabels;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::{Period, YearMonth};

use crate::constants::{
    REQUIRED_NOTE_DEFAULT, REQUIRED_NOTE_HOURS_SEPARATOR, REQUIRED_NOTE_MONTHS_DIFFER,
    REQUIRED_NOTE_OVERRIDDEN, REQUIRED_NOTE_SPREAD,
};
use crate::types::RequiredNote;

/// Words the Required tile's note for the period and the stored required hours.
pub struct RequiredNoteMapper;

impl RequiredNoteMapper {
    pub fn note(period: &Period, required: &RequiredHours) -> RequiredNote {
        match period.single_month() {
            Some(ym) => Self::month_note(ym, required),
            None => Self::spread_note(period, required),
        }
    }

    fn month_note(ym: YearMonth, required: &RequiredHours) -> RequiredNote {
        let hours = required.month_hours(ym);
        let overridden = required.has_override(ym);
        let kind = if overridden {
            REQUIRED_NOTE_OVERRIDDEN
        } else {
            REQUIRED_NOTE_DEFAULT
        };
        RequiredNote {
            text: format!("{hours}{REQUIRED_NOTE_HOURS_SEPARATOR}{kind}"),
            month: Some(ym.to_string()),
            month_label: Some(DateLabels::month_year(ym.first_day())),
            hours,
            overridden,
        }
    }

    fn spread_note(period: &Period, required: &RequiredHours) -> RequiredNote {
        let shared = Self::shared_hours(period, required);
        RequiredNote {
            text: match shared {
                Some(hours) => format!("{hours} h {REQUIRED_NOTE_SPREAD}"),
                None => REQUIRED_NOTE_MONTHS_DIFFER.to_string(),
            },
            month: None,
            month_label: None,
            hours: shared.unwrap_or(required.default_hours()),
            overridden: false,
        }
    }

    /// The hours every touched month shares, if they all agree.
    fn shared_hours(period: &Period, required: &RequiredHours) -> Option<u32> {
        let mut hours = period
            .months()
            .into_iter()
            .map(|ym| required.month_hours(ym));
        let first = hours.next()?;
        hours.all(|h| h == first).then_some(first)
    }
}
