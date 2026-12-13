use std::str::FromStr;

use chrono::NaiveTime;
use rust_decimal::Decimal;
use tallyhour_core::constants::{TIME_FORMAT, TIME_TEXT_LEN};
use tallyhour_core::settings_messages::SettingsMessages;
use tallyhour_core::types::{Settings, SettingsField, SettingsIssue};

use super::InputRules;
use crate::constants::{AMOUNT_NOT_A_NUMBER, REMINDER_BAD_TIME};
use crate::types::SettingsForm;

/// Reads the typed form text into settings, naming the first field that cannot be used.
pub struct SettingsFormParser;

impl SettingsFormParser {
    /// `base` supplies everything the form does not carry (the theme).
    pub fn apply(form: &SettingsForm, base: &Settings) -> Result<Settings, SettingsIssue> {
        let mut settings = base.clone();
        settings.pay_mode = form.pay_mode;
        settings.currency = form.currency;
        settings.amount = Self::amount(&form.amount)?;
        settings.required_hours_default = Self::hours(
            &form.required_hours,
            SettingsField::RequiredHours,
            SettingsMessages::required_hours_range,
        )?;
        settings.overtime = form.overtime;
        settings.deduct_missing = form.deduct_missing;
        settings.rounding = form.rounding;
        settings.your_name = form.your_name.trim().to_string();
        settings.manager_name = form.manager_name.trim().to_string();
        let tracking = &mut settings.tracking;
        tracking.idle_prompt = form.idle_prompt;
        tracking.idle_minutes = Self::hours(
            &form.idle_minutes,
            SettingsField::IdleMinutes,
            SettingsMessages::idle_minutes_min,
        )?;
        tracking.start_reminder = form.start_reminder;
        tracking.reminder_time = Self::reminder_time(&form.reminder_time)?;
        tracking.long_timer_warning = form.long_timer_warning;
        tracking.long_timer_hours = Self::hours(
            &form.long_timer_hours,
            SettingsField::LongTimerHours,
            SettingsMessages::long_timer_hours_min,
        )?;
        tracking.show_in_top_bar = form.show_in_top_bar;
        settings.check()?;
        Ok(settings)
    }

    fn amount(text: &str) -> Result<Decimal, SettingsIssue> {
        Decimal::from_str(text.trim())
            .map_err(|_| SettingsIssue::new(SettingsField::Amount, AMOUNT_NOT_A_NUMBER))
    }

    /// A whole number; its range is left to `Settings::check`.
    fn hours(
        text: &str,
        field: SettingsField,
        message: fn() -> String,
    ) -> Result<u32, SettingsIssue> {
        InputRules::whole_number(text, 0..=u32::MAX)
            .ok_or_else(|| SettingsIssue::new(field, message()))
    }

    fn reminder_time(text: &str) -> Result<NaiveTime, SettingsIssue> {
        Some(text.trim())
            .filter(|text| text.len() == TIME_TEXT_LEN)
            .and_then(|text| NaiveTime::parse_from_str(text, TIME_FORMAT).ok())
            .ok_or_else(|| SettingsIssue::new(SettingsField::ReminderTime, REMINDER_BAD_TIME))
    }
}
