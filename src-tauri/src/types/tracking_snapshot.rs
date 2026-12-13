use tallyhour_core::types::TrackingSettings;

use super::EntryView;

/// What the tracking loop reads from the store on each tick.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackingSnapshot {
    pub running: Option<EntryView>,
    pub tracking: TrackingSettings,
}
