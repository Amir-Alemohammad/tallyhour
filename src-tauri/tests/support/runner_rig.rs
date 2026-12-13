use std::sync::Arc;

use tallyhour_core::constants::MILLIS_PER_HOUR;
use tallyhour_core::types::TrackingSettings;
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::app::{RunnerParts, TrackingRunner};
use tallyhour_lib::services::{DataEpoch, IdleInbox};
use tallyhour_lib::types::{EntryView, TrackingSnapshot};

use super::fakes::{FakeIdle, FakeNotifier, FakeSnapshots, FakeTray, FakeUi};
use super::tray_fixture::TrayFixture;
use super::utc;

/// A tracking runner wired to fakes, with the handles the tests read, in UTC.
pub struct RunnerRig {
    pub runner: TrackingRunner,
    pub snapshots: FakeSnapshots,
    pub idle: FakeIdle,
    pub notifier: FakeNotifier,
    pub tray: FakeTray,
    pub ui: FakeUi,
    pub inbox: Arc<IdleInbox>,
    pub epoch: Arc<DataEpoch>,
}

impl RunnerRig {
    /// Monday December 14, 2026 at 09:30 UTC: the default reminder time.
    pub fn mon_0930() -> i64 {
        utc(2026, 12, 14, 9, 30)
    }

    /// A runner whose snapshot has `running` and the default settings.
    pub fn new(running: Option<EntryView>) -> RunnerRig {
        let snapshots = FakeSnapshots::new(Ok(Self::snapshot(running)));
        let idle = FakeIdle::default();
        let notifier = FakeNotifier::default();
        let tray = FakeTray::default();
        let ui = FakeUi::default();
        let inbox = Arc::new(IdleInbox::default());
        let epoch = Arc::new(DataEpoch::default());
        let runner = TrackingRunner::new(RunnerParts {
            snapshots: Box::new(snapshots.clone()),
            idle: Box::new(idle.clone()),
            notifier: Box::new(notifier.clone()),
            tray: Box::new(tray.clone()),
            ui: Box::new(ui.clone()),
            inbox: Arc::clone(&inbox),
            epoch: Arc::clone(&epoch),
            zone: Box::new(FixedOffsetZone::new(0)),
        });
        RunnerRig {
            runner,
            snapshots,
            idle,
            notifier,
            tray,
            ui,
            inbox,
            epoch,
        }
    }

    /// The default settings with `running` as the running entry.
    pub fn snapshot(running: Option<EntryView>) -> TrackingSnapshot {
        TrackingSnapshot {
            running,
            tracking: TrackingSettings::default(),
        }
    }

    /// Serves a snapshot with `running` from now on.
    pub fn run(&self, running: Option<EntryView>) {
        self.snapshots.set(Ok(Self::snapshot(running)));
    }

    /// "Export spec for salary report" on Platform API, 1:24:05 before `mon_0930()`.
    pub fn spec() -> EntryView {
        Self::spec_started(Self::mon_0930() - 5_045_000)
    }

    /// The same entry (id 7) with another start.
    pub fn spec_started(start_ms: i64) -> EntryView {
        TrayFixture::running_view(7, "Export spec for salary report", "Platform API", start_ms)
    }

    /// Another entry (id 9, "Mobile App") that starts at `start_ms`.
    pub fn next_entry(start_ms: i64) -> EntryView {
        TrayFixture::running_view(9, "Retro", "Mobile App", start_ms)
    }

    /// The entry, started `hours` before `mon_0930()`.
    pub fn spec_hours_old(hours: i64) -> EntryView {
        Self::spec_started(Self::mon_0930() - hours * MILLIS_PER_HOUR)
    }
}
