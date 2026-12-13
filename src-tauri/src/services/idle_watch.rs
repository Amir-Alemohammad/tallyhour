use tallyhour_core::constants::MILLIS_PER_MINUTE;

use crate::types::{EntryView, IdlePeriod};

/// Detects when the user was away from a running timer, including through sleep.
///
/// Pure: the time and the idle seconds are injected, nothing here reads the clock or the OS.
/// A forward clock jump looks like a sleep gap and is asked about; the user decides.
#[derive(Debug, Default)]
pub struct IdleWatch {
    /// The entry (id and start, as ids are reused after a discard) and the instant its
    /// away stretch began.
    away: Option<(i64, i64, i64)>,
    last_tick_ms: Option<i64>,
}

impl IdleWatch {
    /// Feeds one tick. Gives the away period once the user is back from at least
    /// `threshold_minutes` away; `None` or zero for the threshold means the watch is off.
    pub fn observe(
        &mut self,
        now_ms: i64,
        idle_ms: Option<u64>,
        running: Option<&EntryView>,
        threshold_minutes: Option<u32>,
    ) -> Option<IdlePeriod> {
        let period = match (running, threshold_minutes.filter(|minutes| *minutes > 0)) {
            (Some(entry), Some(minutes)) => self.track(
                now_ms,
                idle_ms,
                entry,
                i64::from(minutes) * MILLIS_PER_MINUTE,
            ),
            _ => {
                self.away = None;
                None
            }
        };
        self.last_tick_ms = Some(now_ms);
        period
    }

    /// Forgets the away state and records the tick, so a pause (a prompt is open) is not
    /// taken for a sleep gap afterwards.
    pub fn pause(&mut self, now_ms: i64) {
        self.away = None;
        self.last_tick_ms = Some(now_ms);
    }

    fn track(
        &mut self,
        now_ms: i64,
        idle_ms: Option<u64>,
        entry: &EntryView,
        threshold_ms: i64,
    ) -> Option<IdlePeriod> {
        if self
            .away
            .is_some_and(|(id, start, _)| id != entry.id || start != entry.start_utc_ms)
        {
            self.away = None;
        }
        let idle = idle_ms.map(Self::clamped);
        self.mark_away(entry, self.earliest_since(now_ms, idle, threshold_ms));
        if idle.is_some_and(|idle| idle >= threshold_ms) {
            return None;
        }
        self.returned(now_ms, idle, threshold_ms)
    }

    /// The earliest start of an away stretch this tick shows: the idle source's, or a sleep gap's.
    fn earliest_since(&self, now_ms: i64, idle: Option<i64>, threshold_ms: i64) -> Option<i64> {
        let idle_since = idle
            .filter(|idle| *idle >= threshold_ms)
            .map(|idle| now_ms - idle);
        let sleep_since = self
            .last_tick_ms
            .filter(|last| now_ms - last >= threshold_ms);
        match (idle_since, sleep_since) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    fn mark_away(&mut self, entry: &EntryView, since: Option<i64>) {
        let Some(since) = since else { return };
        let earliest = self.away.map_or(since, |(_, _, known)| known.min(since));
        self.away = Some((entry.id, entry.start_utc_ms, earliest));
    }

    /// Ends the away stretch, if any, and reports it when it was long enough.
    fn returned(
        &mut self,
        now_ms: i64,
        idle: Option<i64>,
        threshold_ms: i64,
    ) -> Option<IdlePeriod> {
        let (entry_id, entry_start_ms, since_ms) = self.away.take()?;
        let period = IdlePeriod {
            entry_id,
            entry_start_ms,
            since_ms,
            back_ms: now_ms - idle.unwrap_or(0),
        }
        .within(entry_start_ms);
        (period.length_ms() >= threshold_ms).then_some(period)
    }

    fn clamped(idle_ms: u64) -> i64 {
        i64::try_from(idle_ms).unwrap_or(i64::MAX)
    }
}
