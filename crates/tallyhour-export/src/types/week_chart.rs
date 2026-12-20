/// One week's bar: its label and the minutes worked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekBar {
    pub label: String,
    pub minutes: i64,
}

/// The weeks of a period as bars, with the period total printed under them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekChart {
    pub bars: Vec<WeekBar>,
    pub total_minutes: i64,
}

impl WeekChart {
    /// The minutes of the longest week; the bar that fills the chart.
    pub fn tallest(&self) -> i64 {
        self.bars.iter().map(|bar| bar.minutes).max().unwrap_or(0)
    }
}
