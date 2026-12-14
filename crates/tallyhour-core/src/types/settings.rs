use chrono::NaiveTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::constants::{
    DEFAULT_IDLE_MINUTES, DEFAULT_LONG_TIMER_HOURS, DEFAULT_REMINDER_HOUR, DEFAULT_REMINDER_MINUTE,
    DEFAULT_REQUIRED_HOURS, MAX_AMOUNT, MAX_AMOUNT_DECIMAL_PLACES, MAX_REQUIRED_HOURS,
    MIN_REQUIRED_HOURS, MIN_TRACKING_VALUE,
};
use crate::settings_messages::SettingsMessages;
use crate::types::{CoreError, Currency, SettingsField, SettingsIssue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum Rounding {
    Off,
    #[serde(rename = "5")]
    Min5,
    #[serde(rename = "15")]
    Min15,
    #[serde(rename = "30")]
    Min30,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum PayMode {
    Monthly,
    Hourly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Overtime {
    #[serde(rename = "1")]
    X1,
    #[serde(rename = "1.25")]
    X1_25,
    #[serde(rename = "1.5")]
    X1_5,
    #[serde(rename = "2")]
    X2,
    #[serde(rename = "0")]
    Unpaid,
}

impl Overtime {
    pub fn factor(&self) -> Decimal {
        match self {
            Overtime::X1 => Decimal::ONE,
            Overtime::X1_25 => Decimal::new(125, 2),
            Overtime::X1_5 => Decimal::new(15, 1),
            Overtime::X2 => Decimal::TWO,
            Overtime::Unpaid => Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackingSettings {
    pub idle_prompt: bool,
    pub idle_minutes: u32,
    pub start_reminder: bool,
    pub reminder_time: NaiveTime,
    pub long_timer_warning: bool,
    pub long_timer_hours: u32,
    pub show_in_top_bar: bool,
}

impl Default for TrackingSettings {
    fn default() -> Self {
        Self {
            idle_prompt: true,
            idle_minutes: DEFAULT_IDLE_MINUTES,
            start_reminder: true,
            reminder_time: NaiveTime::from_hms_opt(
                DEFAULT_REMINDER_HOUR,
                DEFAULT_REMINDER_MINUTE,
                0,
            )
            .expect("default reminder time is a valid time"),
            long_timer_warning: true,
            long_timer_hours: DEFAULT_LONG_TIMER_HOURS,
            show_in_top_bar: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub pay_mode: PayMode,
    pub currency: Currency,
    pub amount: Decimal,
    pub required_hours_default: u32,
    pub overtime: Overtime,
    pub deduct_missing: bool,
    pub rounding: Rounding,
    pub your_name: String,
    pub manager_name: String,
    pub tracking: TrackingSettings,
    pub theme: ThemeChoice,
    /// An IANA zone name; `None` means the computer's zone.
    pub time_zone: Option<String>,
}

impl TrackingSettings {
    fn check(&self) -> Result<(), SettingsIssue> {
        if self.idle_minutes < MIN_TRACKING_VALUE {
            return Err(SettingsIssue::new(
                SettingsField::IdleMinutes,
                SettingsMessages::idle_minutes_min(),
            ));
        }
        if self.long_timer_hours < MIN_TRACKING_VALUE {
            return Err(SettingsIssue::new(
                SettingsField::LongTimerHours,
                SettingsMessages::long_timer_hours_min(),
            ));
        }
        Ok(())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            pay_mode: PayMode::Monthly,
            currency: Currency::Usd,
            amount: Decimal::ZERO,
            required_hours_default: DEFAULT_REQUIRED_HOURS,
            overtime: Overtime::X1,
            deduct_missing: true,
            rounding: Rounding::Off,
            your_name: String::new(),
            manager_name: String::new(),
            tracking: TrackingSettings::default(),
            theme: ThemeChoice::System,
            time_zone: None,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), CoreError> {
        self.check().map_err(CoreError::InvalidSettings)
    }

    /// The first field-level problem, in form order.
    pub fn check(&self) -> Result<(), SettingsIssue> {
        self.check_amount()?;
        self.check_required_hours()?;
        self.tracking.check()
    }

    fn check_amount(&self) -> Result<(), SettingsIssue> {
        let issue = |message| Err(SettingsIssue::new(SettingsField::Amount, message));
        if self.amount < Decimal::ZERO {
            return issue(SettingsMessages::amount_negative());
        }
        if self.amount.normalize().scale() > MAX_AMOUNT_DECIMAL_PLACES {
            return issue(SettingsMessages::amount_decimals());
        }
        if self.amount > MAX_AMOUNT {
            return issue(SettingsMessages::amount_too_large());
        }
        Ok(())
    }

    fn check_required_hours(&self) -> Result<(), SettingsIssue> {
        if (MIN_REQUIRED_HOURS..=MAX_REQUIRED_HOURS).contains(&self.required_hours_default) {
            return Ok(());
        }
        Err(SettingsIssue::new(
            SettingsField::RequiredHours,
            SettingsMessages::required_hours_range(),
        ))
    }
}
