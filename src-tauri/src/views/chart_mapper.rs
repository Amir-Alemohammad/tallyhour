use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::report::{ChartBucket, ChartSeries};

use crate::constants::{CHART_MAX_TICKS, CHART_TICK_GAPS, CHART_TITLE_DAILY, CHART_TITLE_MONTHLY};
use crate::types::{ChartBarView, ChartView, StatusTone};
use tallyhour_core::number_text::NumberText;

/// Formats the chart series as bars, a target line and axis ticks.
pub struct ChartMapper;

impl ChartMapper {
    pub fn view(chart: &ChartSeries) -> ChartView {
        ChartView {
            title: Self::title(chart.daily).to_string(),
            target: NumberText::hm_rounded(chart.target_line_minutes),
            target_percent: NumberText::percent(chart.target_line_minutes, chart.max_minutes),
            bars: chart
                .buckets
                .iter()
                .map(|bucket| Self::bar(bucket, chart))
                .collect(),
            ticks: Self::ticks(&chart.buckets),
        }
    }

    fn title(daily: bool) -> &'static str {
        if daily {
            CHART_TITLE_DAILY
        } else {
            CHART_TITLE_MONTHLY
        }
    }

    fn bar(bucket: &ChartBucket, chart: &ChartSeries) -> ChartBarView {
        let minutes = Decimal::from(bucket.minutes);
        ChartBarView {
            label: bucket.label.clone(),
            tip: format!("{}: {}", bucket.label, DurationFormat::hm(bucket.minutes)),
            height_percent: NumberText::percent(minutes, chart.max_minutes),
            tone: if bucket.met || bucket.weekend {
                StatusTone::Ok
            } else {
                StatusTone::Warn
            },
        }
    }

    /// Labels at every `step`-th bucket, at most `CHART_MAX_TICKS`.
    fn ticks(buckets: &[ChartBucket]) -> Vec<String> {
        let step = (buckets.len().saturating_sub(1) / CHART_TICK_GAPS).max(1);
        buckets
            .iter()
            .step_by(step)
            .take(CHART_MAX_TICKS)
            .map(|bucket| bucket.label.clone())
            .collect()
    }
}
