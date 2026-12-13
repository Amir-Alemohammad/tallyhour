use tallyhour_core::duration::DurationFormat;

use crate::constants::{NO_DESCRIPTION, SUBTITLE_SEPARATOR, TRAY_DOT, TRAY_TOOLTIP};
use crate::types::{EntryView, TrayMenu, TrayModel};

/// Builds the tray model from the running entry and the clock.
pub struct TrayModelMapper;

impl TrayModelMapper {
    pub fn model(running: Option<&EntryView>, now_ms: i64, show_title: bool) -> TrayModel {
        match running {
            Some(entry) => Self::tracking(entry, now_ms, show_title),
            None => TrayModel {
                title: None,
                tooltip: TRAY_TOOLTIP.to_string(),
                menu: TrayMenu::Idle,
            },
        }
    }

    fn tracking(entry: &EntryView, now_ms: i64, show_title: bool) -> TrayModel {
        let elapsed = DurationFormat::hms(now_ms - entry.start_utc_ms);
        TrayModel {
            title: show_title.then(|| format!("{TRAY_DOT}{elapsed}")),
            tooltip: format!("{TRAY_TOOLTIP}{SUBTITLE_SEPARATOR}{elapsed}"),
            menu: TrayMenu::Tracking {
                description: Self::description(entry),
                detail: format!(
                    "{TRAY_DOT}{}{SUBTITLE_SEPARATOR}{elapsed}",
                    entry.project_name
                ),
            },
        }
    }

    fn description(entry: &EntryView) -> String {
        if entry.description.is_empty() {
            NO_DESCRIPTION.to_string()
        } else {
            entry.description.clone()
        }
    }
}
