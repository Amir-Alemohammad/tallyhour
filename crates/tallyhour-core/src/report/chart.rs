use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::{CHART_DAILY_MAX_DAYS, CHART_HEADROOM_FACTOR, CHART_MIN_MAX_MINUTES};
use crate::report::labels::DateLabels;
use crate::required::RequiredHours;
use crate::types::report::{ChartBucket, ChartSeries, ReportRow};
use crate::types::{Period, YearMonth};

/// Builds the bar-chart series: one bucket per day, or per month for long periods.
pub struct ChartBuilder;

impl ChartBuilder {
    pub fn build(rows: &[ReportRow], period: &Period, required: &RequiredHours) -> ChartSeries {
        let daily = period.days() <= CHART_DAILY_MAX_DAYS;
        let buckets = if daily {
            Self::daily_buckets(rows, period, required)
        } else {
            Self::monthly_buckets(rows, period, required)
        };
        let target_line_minutes = Self::target_line(period, required, daily);
        let max_minutes = Self::max_minutes(&buckets, target_line_minutes);
        ChartSeries {
            daily,
            buckets,
            target_line_minutes,
            max_minutes,
        }
    }

    fn daily_buckets(
        rows: &[ReportRow],
        period: &Period,
        required: &RequiredHours,
    ) -> Vec<ChartBucket> {
        let mut minutes: HashMap<NaiveDate, i64> = HashMap::new();
        for row in rows {
            *minutes.entry(row.date).or_default() += row.minutes;
        }
        period
            .start
            .iter_days()
            .take_while(|day| *day <= period.end)
            .map(|day| {
                let target = required.day_target_minutes(day);
                let worked = minutes.get(&day).copied().unwrap_or(0);
                Self::bucket(
                    DateLabels::day(day),
                    worked,
                    target,
                    !WorkCalendar::is_weekday(day),
                )
            })
            .collect()
    }

    fn monthly_buckets(
        rows: &[ReportRow],
        period: &Period,
        required: &RequiredHours,
    ) -> Vec<ChartBucket> {
        let mut minutes: HashMap<YearMonth, i64> = HashMap::new();
        for row in rows {
            *minutes.entry(YearMonth::of(row.date)).or_default() += row.minutes;
        }
        period
            .months()
            .into_iter()
            .map(|ym| {
                let target = required.period_minutes(&Self::month_within(period, ym));
                let worked = minutes.get(&ym).copied().unwrap_or(0);
                Self::bucket(
                    DateLabels::month_year(ym.first_day()),
                    worked,
                    target,
                    false,
                )
            })
            .collect()
    }

    fn month_within(period: &Period, ym: YearMonth) -> Period {
        Period {
            start: period.start.max(ym.first_day()),
            end: period.end.min(ym.last_day()),
        }
    }

    fn bucket(label: String, minutes: i64, target: Decimal, weekend: bool) -> ChartBucket {
        ChartBucket {
            label,
            minutes,
            target_minutes: target,
            weekend,
            met: Decimal::from(minutes) >= target,
        }
    }

    fn target_line(period: &Period, required: &RequiredHours, daily: bool) -> Decimal {
        let divisor = if daily {
            WorkCalendar::weekdays_in_period(period) as usize
        } else {
            period.months().len()
        };
        if divisor == 0 {
            return Decimal::ZERO;
        }
        required.period_minutes(period) / Decimal::from(divisor)
    }

    fn max_minutes(buckets: &[ChartBucket], target_line: Decimal) -> Decimal {
        let largest = buckets.iter().map(|b| b.minutes).max().unwrap_or(0);
        (target_line * CHART_HEADROOM_FACTOR)
            .max(Decimal::from(CHART_MIN_MAX_MINUTES))
            .max(Decimal::from(largest))
    }
}
