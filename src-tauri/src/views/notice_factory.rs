use chrono::NaiveTime;
use tallyhour_core::constants::TIME_FORMAT;
use tallyhour_core::duration::DurationFormat;

use crate::constants::{
    NOTICE_LONG_BODY_MIDDLE, NOTICE_LONG_BODY_PREFIX, NOTICE_LONG_BODY_SUFFIX, NOTICE_LONG_TITLE,
    NOTICE_START_BODY_PREFIX, NOTICE_START_BODY_SUFFIX, NOTICE_START_TITLE,
};
use crate::types::{EntryView, Notice};

/// Builds the text of the reminder notices.
pub struct NoticeFactory;

impl NoticeFactory {
    pub fn start(reminder_time: NaiveTime) -> Notice {
        Notice {
            title: NOTICE_START_TITLE.to_string(),
            body: format!(
                "{NOTICE_START_BODY_PREFIX}{}{NOTICE_START_BODY_SUFFIX}",
                reminder_time.format(TIME_FORMAT)
            ),
        }
    }

    pub fn long_timer(running: &EntryView, minutes: i64) -> Notice {
        Notice {
            title: NOTICE_LONG_TITLE.to_string(),
            body: format!(
                "{NOTICE_LONG_BODY_PREFIX}{}{NOTICE_LONG_BODY_MIDDLE}{}{NOTICE_LONG_BODY_SUFFIX}",
                running.project_name,
                DurationFormat::hm(minutes)
            ),
        }
    }
}
