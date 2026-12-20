use crate::document::{
    EntrySection, FooterText, GroupSection, HoursSection, InfoRows, PaySection, SettingsSection,
    WeeklySection,
};
use crate::filter_text::FilterText;
use crate::section_plan::SectionPlan;
use crate::types::{ExportDocument, Section, SectionSet, StatementInput};

/// Assembles the header and one section per builder, in print order.
pub struct DocumentBuilder;

impl DocumentBuilder {
    pub fn build(input: &StatementInput) -> ExportDocument {
        let set = SectionPlan::sections(input.kind, &input.options);
        let settings = input.settings;
        let period = input.report.period;
        let filters = FilterText::describe(&input.filters);
        ExportDocument {
            kind: input.kind,
            title: input.kind.title().to_string(),
            period,
            period_label: period.label(),
            zone_label: input.zone_label.clone(),
            zone_name: input.zone_name.clone(),
            employee: settings.your_name.clone(),
            manager: settings.manager_name.clone(),
            info: InfoRows::rows(input, filters.as_deref()),
            filters,
            currency: settings.currency,
            sections: Self::sections(input, &set),
            signature: set.signature,
            footer: FooterText::of(input),
        }
    }

    fn sections(input: &StatementInput, set: &SectionSet) -> Vec<Section> {
        let mut sections = Vec::new();
        if set.statement {
            sections.push(HoursSection::build(input));
            sections.push(PaySection::build(input));
            sections.push(SettingsSection::build(input));
        }
        if set.groups {
            sections.push(GroupSection::build(input));
        }
        if set.weekly {
            sections.push(WeeklySection::build(input));
        }
        if set.entries {
            sections.push(EntrySection::build(input));
        }
        sections
    }
}
