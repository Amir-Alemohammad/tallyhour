use std::panic::{self, AssertUnwindSafe};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tallyhour_store::clock::Clock;

use super::runner_parts::RunnerParts;
use crate::constants::{
    TICK_MS, TRACKING_SNAPSHOT_FAILED, TRACKING_THREAD, TRACKING_THREAD_FAILED,
    TRACKING_TICK_PANICKED,
};
use crate::services::{IdleFallback, TrackingLoop};
use crate::types::{TickInput, TickOutput};
use crate::views::IdlePromptMapper;

/// Runs the tracking loop against the adapters: reads the snapshot and idle time, ticks, and
/// applies what the tick asks for.
pub struct TrackingRunner {
    parts: RunnerParts,
    tracking: TrackingLoop,
    idle: IdleFallback,
    /// The data epoch the state above was built in.
    epoch: u64,
}

impl TrackingRunner {
    pub fn new(parts: RunnerParts) -> TrackingRunner {
        let epoch = parts.epoch.current();
        TrackingRunner {
            parts,
            tracking: TrackingLoop::default(),
            idle: IdleFallback::default(),
            epoch,
        }
    }

    /// One tick at `now_ms`. A failed snapshot is logged and changes nothing; a panic in the
    /// tick is caught and logged, so one bad tick does not end the loop.
    pub fn step(&mut self, now_ms: i64) {
        if panic::catch_unwind(AssertUnwindSafe(|| self.tick(now_ms))).is_err() {
            eprintln!("{TRACKING_TICK_PANICKED}");
        }
    }

    fn tick(&mut self, now_ms: i64) {
        let snapshot = match self.parts.snapshots.snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => {
                eprintln!("{TRACKING_SNAPSHOT_FAILED}{error}");
                return;
            }
        };
        // Checked after the snapshot. A restore bumps the epoch under the database lock, so a
        // snapshot of restored data always comes with the bumped epoch. A restore that lands
        // just after the snapshot was read also shows as a bump, with a snapshot of the old
        // data; so a changed epoch skips the rest of this tick either way, and the next tick
        // reads the restored data with fresh state.
        if self.forget_replaced_data() {
            return;
        }
        if self.parts.inbox.expire_unless(snapshot.running.as_ref()) {
            self.parts.ui.timer_changed();
        }
        let input = TickInput {
            now_ms,
            local_now: self.parts.zone.local(now_ms),
            idle_ms: self.idle.idle_ms(self.parts.idle.idle_ms()),
            prompt_open: self.parts.inbox.is_open(),
            snapshot,
        };
        let output = self.tracking.tick(&input);
        self.apply(&input, output);
    }

    /// After a restore, starts over: the idle watch, the long-timer warning, the start
    /// reminder, the idle fallback, the cached tray model and a waiting idle prompt all
    /// described the old data. A dropped prompt is signalled, so the window closes it. True
    /// when the epoch moved.
    fn forget_replaced_data(&mut self) -> bool {
        let epoch = self.parts.epoch.current();
        if epoch == self.epoch {
            return false;
        }
        self.epoch = epoch;
        self.tracking = TrackingLoop::default();
        self.idle = IdleFallback::default();
        if self.parts.inbox.clear() {
            self.parts.ui.timer_changed();
        }
        true
    }

    /// Ticks every `TICK_MS` on the clock, on its own named thread, for the life of the app.
    pub fn spawn(mut self) -> JoinHandle<()> {
        thread::Builder::new()
            .name(TRACKING_THREAD.to_string())
            .spawn(move || loop {
                self.step(Clock::now_ms());
                thread::sleep(Duration::from_millis(TICK_MS));
            })
            .expect(TRACKING_THREAD_FAILED)
    }

    fn apply(&self, input: &TickInput, output: TickOutput) {
        for change in &output.tray {
            self.parts.tray.apply(change);
        }
        for notice in &output.notices {
            self.parts.notifier.notify(notice);
        }
        let (Some(period), Some(running)) = (output.idle, input.snapshot.running.as_ref()) else {
            return;
        };
        let zone = self.parts.zone.as_ref();
        let held = self.parts.inbox.put(period, |prompt_id| {
            IdlePromptMapper::view(prompt_id, &period, running, zone)
        });
        if let Some(prompt) = held {
            self.parts.ui.idle_prompt(&prompt);
        }
    }
}
