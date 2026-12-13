/// One read of how long the user has been idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdleReading {
    /// Idle for this many milliseconds.
    Ms(u64),
    /// This system cannot tell idle time; only sleep gaps count.
    NoSource,
    /// The read failed this time (a brief D-Bus error, say).
    Failed,
}
