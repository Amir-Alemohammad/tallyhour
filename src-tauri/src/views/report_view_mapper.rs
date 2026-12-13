use std::collections::HashMap;

use tallyhour_core::duration::DurationFormat;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::types::report::Report;
use tallyhour_core::zone::LocalZone;

use super::{
    CatalogLookup, ChartMapper, DetailMapper, EntryViewMapper, GroupMapper, KpiMapper,
    PeriodViewMapper, RequiredNoteMapper, WeeklyMapper,
};
use crate::services::ReportSource;
use crate::types::{DetailPage, FilterOptions, ReportView};

/// Assembles every part of a report screen from one loaded source and its built report.
pub struct ReportViewMapper<'a> {
    source: &'a ReportSource,
    zone: &'a dyn LocalZone,
    lookup: CatalogLookup,
}

impl<'a> ReportViewMapper<'a> {
    pub fn new(source: &'a ReportSource, zone: &'a dyn LocalZone) -> ReportViewMapper<'a> {
        ReportViewMapper {
            source,
            zone,
            lookup: CatalogLookup::new(source.projects.clone(), source.tags.clone()),
        }
    }

    pub fn view(&self, report: &Report, options: FilterOptions, detail_limit: usize) -> ReportView {
        let pay = &report.pay;
        let note = RequiredNoteMapper::note(&report.period, &self.source.required);
        ReportView {
            period: PeriodViewMapper::view(&report.period),
            entry_count: report.rows.len() as u32,
            empty: report.rows.is_empty(),
            kpis: KpiMapper::kpis(report, &self.source.settings, note),
            hourly_rate: MoneyFormat::format(pay.hourly_rate, pay.currency),
            chart: ChartMapper::view(&report.chart),
            groups: GroupMapper::rows(&report.groups, &report.group_values, pay.currency),
            total_hours: DurationFormat::hm(report.worked_minutes),
            total_value: MoneyFormat::format(report.worked_value, pay.currency),
            detail: self.detail(report, detail_limit),
            weekly: WeeklyMapper::view(&report.weekly),
            options,
        }
    }

    fn detail(&self, report: &Report, limit: usize) -> DetailPage {
        let entries: HashMap<_, _> = self.source.entries.iter().map(|e| (e.id, e)).collect();
        let mapper = EntryViewMapper::new(&self.lookup, self.zone);
        DetailMapper::page(&report.rows, &entries, &mapper, limit)
    }
}
