use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::number_text::NumberText;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::pay::{PayBreakdown, PayDifference};
use tallyhour_core::types::report::{BillableFilter, Group, Report, ReportRow, WeeklyMatrix};

use crate::constants::{
    JSON_BILLABLE_ANY, JSON_BILLABLE_NO, JSON_BILLABLE_YES, JSON_GENERATOR, JSON_SCHEMA_VERSION,
    TIME_HM_FORMAT,
};
use crate::export_rows::ExportRows;
use crate::filter_text::FilterText;
use crate::section_plan::SectionPlan;
use crate::types::{
    JsonEntry, JsonExport, JsonFilters, JsonGroupRow, JsonGroups, JsonPay, JsonPeriod,
    JsonSettings, JsonTotals, JsonWeekColumn, JsonWeekRow, JsonWeekly, StatementInput,
};

/// Maps a statement input to the schema 1 structure, borrowing from it.
pub struct JsonDocument;

impl JsonDocument {
    pub fn of<'a>(input: &'a StatementInput) -> JsonExport<'a> {
        let set = SectionPlan::sections(input.kind, &input.options);
        let report = input.report;
        let settings = input.settings;
        JsonExport {
            schema: JSON_SCHEMA_VERSION,
            generator: JSON_GENERATOR,
            report: input.kind.slug(),
            title: input.kind.title(),
            period: JsonPeriod {
                start: report.period.start,
                end: report.period.end,
                label: report.period.label(),
            },
            employee: &settings.your_name,
            manager: &settings.manager_name,
            filters: Self::filters(input),
            totals: Self::totals(report),
            pay: set.statement.then(|| Self::pay(input)),
            settings: JsonSettings {
                pay_mode: settings.pay_mode,
                currency: settings.currency,
                amount: settings.amount,
                required_hours_default: settings.required_hours_default,
                required_note: &input.required_note,
                overtime: settings.overtime,
                deduct_missing: settings.deduct_missing,
                rounding: settings.rounding,
            },
            groups: set.groups.then(|| Self::groups(report)),
            weekly: set.weekly.then(|| Self::weekly(&report.weekly)),
            entries: set.entries.then(|| Self::entries(report)),
        }
    }

    fn filters<'a>(input: &'a StatementInput) -> JsonFilters<'a> {
        JsonFilters {
            project: input.filters.project.as_deref(),
            tag: input.filters.tag.as_deref(),
            billable: Self::billable(input.filters.billable),
            text: FilterText::describe(&input.filters),
        }
    }

    fn billable(filter: BillableFilter) -> &'static str {
        match filter {
            BillableFilter::Any => JSON_BILLABLE_ANY,
            BillableFilter::Yes => JSON_BILLABLE_YES,
            BillableFilter::No => JSON_BILLABLE_NO,
        }
    }

    fn totals(report: &Report) -> JsonTotals {
        let pay = &report.pay;
        let required = NumberText::whole_minutes(pay.required_minutes);
        let difference = PayDifference::of(pay);
        JsonTotals {
            entries: report.rows.len(),
            worked_minutes: report.worked_minutes,
            worked: DurationFormat::hm(report.worked_minutes),
            worked_decimal_hours: NumberText::decimal_hours(report.worked_minutes),
            required_minutes: required,
            required: DurationFormat::hm(required),
            difference_minutes: if difference.extra {
                difference.minutes
            } else {
                -difference.minutes
            },
            difference: difference.signed_hm(),
        }
    }

    fn pay(input: &StatementInput) -> JsonPay {
        let pay: &PayBreakdown = &input.report.pay;
        let money = |amount| MoneyFormat::plain(amount, pay.currency);
        JsonPay {
            hourly_rate: money(pay.hourly_rate),
            regular_label: PayLabels::regular(pay.mode, input.settings.deduct_missing),
            regular_pay: money(pay.regular_pay),
            overtime_minutes: NumberText::whole_minutes(pay.overtime_minutes),
            overtime_factor: pay.overtime_factor,
            overtime_pay: money(pay.overtime_pay),
            total: money(pay.total),
        }
    }

    fn groups(report: &Report) -> JsonGroups<'_> {
        JsonGroups {
            by: report.group_by,
            rows: report.groups.iter().map(Self::group_row).collect(),
        }
    }

    fn group_row(group: &Group) -> JsonGroupRow<'_> {
        JsonGroupRow {
            key: &group.key,
            name: &group.name,
            subtitle: group.subtitle.as_deref(),
            entries: group.entry_count,
            minutes: group.minutes,
            hours: DurationFormat::hm(group.minutes),
            decimal_hours: NumberText::decimal_hours(group.minutes),
            share: NumberText::percent(group.share, Decimal::ONE),
        }
    }

    fn weekly(weekly: &WeeklyMatrix) -> JsonWeekly<'_> {
        JsonWeekly {
            columns: weekly
                .columns
                .iter()
                .map(|week| JsonWeekColumn {
                    start: week.start,
                    end: week.end,
                    label: &week.label,
                })
                .collect(),
            rows: weekly
                .rows
                .iter()
                .map(|row| JsonWeekRow {
                    name: &row.group.name,
                    minutes: &row.cells,
                    total: row.group.minutes,
                })
                .collect(),
            totals: &weekly.totals,
            total: weekly.total,
        }
    }

    fn entries(report: &Report) -> Vec<JsonEntry<'_>> {
        ExportRows::oldest_first(report)
            .into_iter()
            .map(Self::entry)
            .collect()
    }

    fn entry(row: &ReportRow) -> JsonEntry<'_> {
        JsonEntry {
            date: row.date,
            start: row.start.format(TIME_HM_FORMAT).to_string(),
            end: row.end.format(TIME_HM_FORMAT).to_string(),
            end_date: row.end_date,
            minutes: row.minutes,
            duration: DurationFormat::hm(row.minutes),
            decimal_hours: NumberText::decimal_hours(row.minutes),
            project: &row.project_name,
            description: &row.description,
            tags: &row.tag_names,
            billable: row.billable,
        }
    }
}
