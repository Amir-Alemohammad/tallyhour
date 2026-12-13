use tallyhour_core::constants::TIME_FORMAT;
use tallyhour_core::types::Settings;

use crate::types::SettingsForm;

/// Turns stored settings into the text the settings form shows.
pub struct SettingsFormMapper;

impl SettingsFormMapper {
    pub fn form(settings: &Settings) -> SettingsForm {
        let tracking = &settings.tracking;
        SettingsForm {
            pay_mode: settings.pay_mode,
            currency: settings.currency,
            amount: settings.amount.normalize().to_string(),
            required_hours: settings.required_hours_default.to_string(),
            overtime: settings.overtime,
            deduct_missing: settings.deduct_missing,
            rounding: settings.rounding,
            your_name: settings.your_name.clone(),
            manager_name: settings.manager_name.clone(),
            idle_prompt: tracking.idle_prompt,
            idle_minutes: tracking.idle_minutes.to_string(),
            start_reminder: tracking.start_reminder,
            reminder_time: tracking.reminder_time.format(TIME_FORMAT).to_string(),
            long_timer_warning: tracking.long_timer_warning,
            long_timer_hours: tracking.long_timer_hours.to_string(),
            show_in_top_bar: tracking.show_in_top_bar,
        }
    }
}
