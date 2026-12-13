/// Where one entry sits inside a day column of the calendar window, in minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockSpan {
    /// Minutes below the window start, already moved for the minimum height.
    pub top: i64,
    /// Drawn height in minutes, at least the minimum block height.
    pub height: i64,
    /// The length from the clamped top to the end (capped at the window end) before the
    /// minimum applies; negative while the entry ends above the window.
    pub visible: i64,
    pub cut_top: bool,
    pub cut_bottom: bool,
}
