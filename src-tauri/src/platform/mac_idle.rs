use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};

use tallyhour_core::constants::MILLIS_PER_SECOND;

use crate::constants::MAC_ANY_INPUT_EVENT;
use crate::ports::IdleSource;
use crate::types::IdleReading;

/// Idle time from the macOS session's last input event.
pub struct MacIdle;

impl IdleSource for MacIdle {
    fn idle_ms(&mut self) -> IdleReading {
        let seconds = CGEventSource::seconds_since_last_event_type(
            CGEventSourceStateID::CombinedSessionState,
            CGEventType(MAC_ANY_INPUT_EVENT),
        );
        Self::reading(seconds)
    }
}

impl MacIdle {
    /// A negative or non-finite number of seconds is a failed read.
    fn reading(seconds: f64) -> IdleReading {
        if seconds.is_finite() && seconds >= 0.0 {
            IdleReading::Ms((seconds * MILLIS_PER_SECOND as f64) as u64)
        } else {
            IdleReading::Failed
        }
    }
}
