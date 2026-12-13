use crate::types::IdleReading;

/// Tells how long the user has been idle.
pub trait IdleSource {
    fn idle_ms(&mut self) -> IdleReading;
}
