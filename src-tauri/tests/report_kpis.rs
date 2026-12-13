mod support;

use std::collections::BTreeMap;

use rust_decimal_macros::dec;
use support::{d, kpis, monthly, november, ym};
use tallyhour_core::number_text::NumberText;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::{Currency, Overtime, PayMode, Period, Settings};
use tallyhour_lib::types::{DurationKpi, MoneyKpi, RequiredNote, StatusTone};
use tallyhour_lib::views::{DisplayText, KpiMapper, RequiredNoteMapper};

#[test]
fn spec_example_tiles() {
    let k = kpis(&monthly(), november(), 9045);
    assert_eq!(
        k.worked,
        DurationKpi {
            sign: "".into(),
            hours: "150".into(),
            minutes: Some("45".into())
        }
    );
    assert_eq!(
        (k.worked_note.as_str(), k.progress_percent, k.met),
        ("1 entry · 104% of required", 100, true)
    );
    assert_eq!(
        k.required,
        DurationKpi {
            sign: "".into(),
            hours: "145".into(),
            minutes: None
        }
    );
    assert_eq!(
        (
            k.difference_label.as_str(),
            k.difference_tone,
            k.difference_note.as_str()
        ),
        ("Extra hours", StatusTone::Warn, "Paid at 1×")
    );
    assert_eq!(
        k.difference,
        DurationKpi {
            sign: "+".into(),
            hours: "5".into(),
            minutes: Some("45".into())
        }
    );
    assert_eq!(
        k.salary,
        MoneyKpi {
            prefix: "$".into(),
            amount: "2,703.10".into(),
            suffix: "".into()
        }
    );
    assert_eq!(k.salary_note, "Monthly salary, overtime at 1×");
}

#[test]
fn missing_hours_deducted_or_not() {
    let k = kpis(&monthly(), november(), 6000);
    assert_eq!(
        (k.worked_note.as_str(), k.progress_percent, k.met),
        ("1 entry · 69% of required", 69, false)
    );
    assert_eq!(
        (
            k.difference_label.as_str(),
            k.difference.sign.as_str(),
            k.difference.hours.as_str()
        ),
        ("Missing hours", "−", "45")
    );
    assert_eq!(
        (
            k.difference_tone,
            k.difference_note.as_str(),
            k.salary.amount.as_str()
        ),
        (StatusTone::Danger, "Deducted from salary", "1,793.10")
    );
    let fixed = kpis(
        &Settings {
            deduct_missing: false,
            ..monthly()
        },
        november(),
        6000,
    );
    assert_eq!(
        (fixed.difference_note.as_str(), fixed.salary.amount.as_str()),
        ("Not deducted", "2,600.00")
    );
    let hourly = kpis(
        &Settings {
            pay_mode: PayMode::Hourly,
            amount: dec!(20),
            ..Settings::default()
        },
        november(),
        6000,
    );
    assert_eq!(
        (
            hourly.difference_note.as_str(),
            hourly.salary_note.as_str(),
            hourly.salary.amount.as_str()
        ),
        ("Not deducted", "Hourly rate × hours", "2,000.00")
    );
}

#[test]
fn irt_and_unpaid_overtime_notes() {
    let k = kpis(
        &Settings {
            currency: Currency::Irt,
            overtime: Overtime::Unpaid,
            ..monthly()
        },
        november(),
        9045,
    );
    assert_eq!(
        k.salary,
        MoneyKpi {
            prefix: "".into(),
            amount: "2,600".into(),
            suffix: "IRT".into()
        }
    );
    assert_eq!(
        (k.difference_note.as_str(), k.salary_note.as_str()),
        ("Not paid", "Monthly salary, overtime not paid")
    );
}

#[test]
fn a_period_with_no_required_time() {
    let saturday = Period::new(d(2026, 11, 7), d(2026, 11, 7)).unwrap();
    let k = kpis(&monthly(), saturday, 120);
    assert_eq!(
        (k.required.hours.as_str(), k.required.minutes.clone()),
        ("0", None)
    );
    assert_eq!((k.worked_note.as_str(), k.progress_percent), ("1 entry", 0));
    assert_eq!(
        (k.difference_label.as_str(), k.difference.hours.as_str()),
        ("Extra hours", "2")
    );
}

#[test]
fn large_hours_are_grouped() {
    assert_eq!(KpiMapper::duration(dec!(74045.6), "").hours, "1,234");
    assert_eq!(
        KpiMapper::duration(dec!(74045.6), "").minutes.as_deref(),
        Some("06")
    );
}

#[test]
fn required_note_for_months_and_other_periods() {
    let none = RequiredHours::new(145, BTreeMap::new());
    let nov = RequiredNoteMapper::note(&november(), &none);
    assert_eq!(
        nov,
        RequiredNote {
            text: "145h · default".into(),
            month: Some("2026-11".into()),
            month_label: Some("Nov 2026".into()),
            hours: 145,
            overridden: false
        }
    );
    let set = RequiredHours::new(145, BTreeMap::from([(ym(2026, 11), 120)]));
    assert_eq!(
        RequiredNoteMapper::note(&november(), &set).text,
        "120h · set for this month"
    );
    assert!(RequiredNoteMapper::note(&november(), &set).overridden);
    let week = Period::new(d(2026, 11, 2), d(2026, 11, 8)).unwrap();
    assert_eq!(
        RequiredNoteMapper::note(&week, &none).text,
        "145 h a month, spread over working days"
    );
    assert_eq!(RequiredNoteMapper::note(&week, &none).month, None);
    let two = Period::new(d(2026, 10, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(
        RequiredNoteMapper::note(&two, &set).text,
        "Months differ; spread over working days"
    );
}

#[test]
fn display_text_rules() {
    assert_eq!(
        (
            NumberText::percent(dec!(4115), dec!(9045)),
            NumberText::percent(dec!(1), dec!(0))
        ),
        ("45.5".into(), "0.0".into())
    );
    assert_eq!(
        (DisplayText::entries(1), DisplayText::entries(71)),
        ("1 entry".into(), "71 entries".into())
    );
    assert_eq!(NumberText::hm_rounded(dec!(414.2857)), "6:54");
}

#[test]
fn a_difference_that_rounds_to_zero_reads_as_extra() {
    let week = Period::new(d(2026, 11, 2), d(2026, 11, 6)).unwrap();
    let k = kpis(&monthly(), week, 2071);
    assert_eq!(
        (k.difference_label.as_str(), k.difference_tone),
        ("Extra hours", StatusTone::Warn)
    );
    assert_eq!(
        k.difference,
        DurationKpi {
            sign: "+".into(),
            hours: "0".into(),
            minutes: None
        }
    );
    assert_eq!(k.difference_note, "Paid at 1×");
}

#[test]
fn a_sub_minute_shortfall_counts_as_met_like_its_extra_label() {
    // One day of 145h over 21 working days is 414.29 min; 414 min falls 0.29 min short.
    let day = Period::new(d(2026, 11, 2), d(2026, 11, 2)).unwrap();
    let k = kpis(&monthly(), day, 414);
    assert_eq!(
        (
            k.met,
            k.difference_label.as_str(),
            k.difference.hours.as_str()
        ),
        (true, "Extra hours", "0")
    );
}
