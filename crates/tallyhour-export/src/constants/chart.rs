use super::{ROW_HEIGHT, SMALL_SIZE};

/// More weeks than this print as the week table instead of a chart.
pub const CHART_MAX_BARS: usize = 13;
/// Height of the tallest bar, in points.
pub const CHART_BAR_AREA: f32 = 140.0;
/// Space between a bar and its value label.
pub const CHART_VALUE_GAP: f32 = 4.0;
/// The week labels' baseline, below the base line.
pub const CHART_LABEL_GAP: f32 = 12.0;
/// Distance between the two baselines of a wrapped week label.
pub const CHART_LABEL_LINE: f32 = 10.0;
/// Space kept free on each side of a week label, so neighbours never touch.
pub const CHART_LABEL_SIDE_GAP: f32 = 4.0;
/// Room under the base line for the week labels, two lines tall.
pub const CHART_LABELS_HEIGHT: f32 = CHART_LABEL_GAP + CHART_LABEL_LINE + 4.0;
/// Where a week label wraps, right after this mark.
pub const CHART_LABEL_BREAK: char = '–';
/// Width of a bar as a share of its slot.
pub const CHART_BAR_SHARE: f32 = 0.56;
pub const CHART_BAR_MAX_WIDTH: f32 = 44.0;
/// Value labels, the bar area, the week labels and the total line: kept on one page.
pub const CHART_HEIGHT: f32 =
    SMALL_SIZE + CHART_VALUE_GAP + CHART_BAR_AREA + CHART_LABELS_HEIGHT + ROW_HEIGHT;
