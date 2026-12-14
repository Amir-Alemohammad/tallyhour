use chrono::NaiveDateTime;

/// Converts UTC epoch milliseconds into a local wall-clock time.
pub trait LocalZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime;

    /// The inverse of `local`. An ambiguous (fall-back) time maps to the earliest
    /// instant; a skipped (spring-forward) time gives `None`.
    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64>;

    /// Whether `local` names two instants (a fall-back hour). A zone without
    /// offset changes never repeats an hour.
    fn is_ambiguous(&self, _local: NaiveDateTime) -> bool {
        false
    }
}
