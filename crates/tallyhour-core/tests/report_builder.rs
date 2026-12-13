mod support;

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use support::{nov, november_entries, projects, tags};
use tallyhour_core::constants::MAX_AMOUNT;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::report::builder::ReportBuilder;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::{GroupBy, ProjectFilter, ReportFilter, ReportInput};
use tallyhour_core::types::tag::Tag;
use tallyhour_core::types::{CoreError, Currency, PayMode, Settings};
use tallyhour_core::zone::FixedOffsetZone;

/// Owns the data a `ReportInput` borrows.
struct Fixture {
    entries: Vec<TimeEntry>,
    projects: Vec<Project>,
    tags: Vec<Tag>,
    settings: Settings,
    required: RequiredHours,
    filter: ReportFilter,
    zone: FixedOffsetZone,
}

impl Fixture {
    fn input(&self) -> ReportInput<'_> {
        ReportInput {
            entries: &self.entries,
            projects: &self.projects,
            tags: &self.tags,
            settings: &self.settings,
            required: &self.required,
            period: nov(),
            filter: self.filter,
            group_by: GroupBy::Project,
            zone: &self.zone,
        }
    }
}

fn fixture(entries: Vec<TimeEntry>, filter: ReportFilter) -> Fixture {
    Fixture {
        entries,
        projects: projects(),
        tags: tags(),
        settings: Settings {
            pay_mode: PayMode::Monthly,
            currency: Currency::Usd,
            amount: dec!(2600),
            ..Settings::default()
        },
        required: RequiredHours::new(145, Default::default()),
        filter,
        zone: FixedOffsetZone::new(0),
    }
}

#[test]
fn november_report_end_to_end() {
    let f = fixture(november_entries(), ReportFilter::default());
    let r = ReportBuilder::build(&f.input());
    assert_eq!(r.worked_minutes, 9045);
    assert_eq!(r.pay.total, dec!(2703.10));
    assert_eq!(r.groups.len(), r.group_values.len());
}

#[test]
fn salary_follows_filters_against_unfiltered_required() {
    let only_meetings = ReportFilter {
        project: ProjectFilter::Only(ProjectId(2)),
        ..Default::default()
    };
    let f = fixture(november_entries(), only_meetings);
    let r = ReportBuilder::build(&f.input());
    assert!(r.worked_minutes < 9045);
    assert_eq!(r.pay.required_minutes, dec!(8700));
    assert!(r.pay.difference_minutes < dec!(0));
}

#[test]
fn group_value_is_exact_rate_rounded_once() {
    let f = fixture(november_entries(), ReportFilter::default());
    let r = ReportBuilder::build(&f.input());
    let minutes = Decimal::from(r.groups[0].minutes);
    let exact = minutes / dec!(60) * dec!(2600) / dec!(145);
    assert_eq!(r.group_values[0], MoneyFormat::round(exact, Currency::Usd));
}

#[test]
fn try_build_matches_build_for_valid_settings() {
    let f = fixture(november_entries(), ReportFilter::default());
    assert_eq!(
        ReportBuilder::try_build(&f.input()).unwrap(),
        ReportBuilder::build(&f.input())
    );
}

#[test]
fn try_build_rejects_invalid_settings_instead_of_panicking() {
    let mut f = fixture(november_entries(), ReportFilter::default());
    f.settings.amount = MAX_AMOUNT * dec!(10);
    assert!(matches!(
        ReportBuilder::try_build(&f.input()),
        Err(CoreError::InvalidSettings(_))
    ));
}

#[test]
fn worked_value_is_worked_minutes_at_the_exact_rate() {
    let f = fixture(november_entries(), ReportFilter::default());
    let r = ReportBuilder::build(&f.input());
    assert_eq!(r.worked_value, dec!(2703.10)); // 9045 min × 2600 / 8700
}
