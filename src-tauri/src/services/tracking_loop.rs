use crate::types::{IdlePeriod, Notice, TickInput, TickOutput, TrayChange, TrayModel};
use crate::views::{NoticeFactory, TrayDiff, TrayModelMapper};

use super::idle_watch::IdleWatch;
use super::long_timer_watch::LongTimerWatch;
use super::start_reminder::StartReminder;

/// One tick of tracking: the tray changes, the notices due and an away period, from the
/// snapshot and the injected time. Keeps what it needs between ticks; touches nothing.
#[derive(Debug, Default)]
pub struct TrackingLoop {
    tray: Option<TrayModel>,
    idle: IdleWatch,
    reminder: StartReminder,
    long_timer: LongTimerWatch,
}

impl TrackingLoop {
    pub fn tick(&mut self, input: &TickInput) -> TickOutput {
        TickOutput {
            tray: self.tray_changes(input),
            notices: self.notices(input),
            idle: self.idle_period(input),
        }
    }

    /// What changed in the tray since the last tick.
    fn tray_changes(&mut self, input: &TickInput) -> Vec<TrayChange> {
        let snapshot = &input.snapshot;
        let next = TrayModelMapper::model(
            snapshot.running.as_ref(),
            input.now_ms,
            snapshot.tracking.show_in_top_bar,
        );
        let changes = TrayDiff::changes(self.tray.as_ref(), &next);
        self.tray = Some(next);
        changes
    }

    /// The start reminder first, then the long-timer warning.
    fn notices(&mut self, input: &TickInput) -> Vec<Notice> {
        let running = input.snapshot.running.as_ref();
        let tracking = &input.snapshot.tracking;
        let mut notices = Vec::new();
        if self
            .reminder
            .due(input.local_now, tracking, running.is_some())
        {
            notices.push(NoticeFactory::start(tracking.reminder_time));
        }
        if let Some(entry) = running {
            if let Some(minutes) = self.long_timer.due(input.now_ms, Some(entry), tracking) {
                notices.push(NoticeFactory::long_timer(entry, minutes));
            }
        }
        notices
    }

    /// An away period to ask about; the watch is paused while a prompt is open.
    fn idle_period(&mut self, input: &TickInput) -> Option<IdlePeriod> {
        if input.prompt_open {
            self.idle.pause(input.now_ms);
            return None;
        }
        let tracking = &input.snapshot.tracking;
        self.idle.observe(
            input.now_ms,
            input.idle_ms,
            input.snapshot.running.as_ref(),
            tracking.idle_prompt.then_some(tracking.idle_minutes),
        )
    }
}
