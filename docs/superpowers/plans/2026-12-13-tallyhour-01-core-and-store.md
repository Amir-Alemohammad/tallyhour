# Tallyhour Plan 1: Core Logic and Store — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the Rust workspace with the pure domain logic and the SQLite store:
- the domain logic covers required hours, pay, rounding, periods, reports, the weekly matrix and the chart series;
- the store keeps projects, tags, entries, the running timer, settings and month overrides.

Both are fully tested, with no UI yet.

**Architecture:** A Cargo workspace with two library crates:
- `tallyhour-core` holds pure functions and types. It does no I/O; time zones are injected through a `LocalZone` trait.
- `tallyhour-store` wraps `rusqlite`: migrations plus one repository per aggregate. It returns `tallyhour-core` types.

The Tauri app, the UI and the exports come in later plans and consume these crates.

**Tech Stack:**
- Rust 1.98.1
- `chrono` (dates and local time)
- `rust_decimal` (money and minute arithmetic; no floating point)
- `serde` / `serde_json`
- `thiserror`
- `rusqlite` with `bundled`
- GitHub Actions for CI

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 6.1, 6.2, 6.5, 7, 8 and 11 apply to this plan.

## Plan series

The spec is delivered as a series of plans. Each one ends in working, tested software. Only this plan is written now; each later plan is written when the one before it is done.

1. **Core logic and store** (this plan)
2. App shell and design system: the Tauri app, data-folder paths, the Svelte setup, theme tokens and shared controls, plus the Time tracker screen with the timer, manual mode, recent entries and the edit dialog
3. Projects and Tags screens, and Settings (including month overrides)
4. Reports screen (period picker, tabs, filters, KPIs, chart)
5. Exports (the `tallyhour-export` crate and the export dialog)
6. Calendar screen
7. Tray and top bar, idle detection, reminders and the long-timer warning
8. Clockify import, backup and restore
9. Release pipeline and README

## Global Constraints

- **Toolchain:** `rust-toolchain.toml` sets channel `1.98.1` with components `rustfmt` and `clippy`.
- **Dependency versions:** every dependency is pinned exactly (`=x.y.z`), to the latest stable release when the project is scaffolded.
- **License:** MIT.
- **Testing on the owner's machine** (it has limited memory):
  - Run tests one file at a time, always with `-- --test-threads=1`.
  - Never run `cargo test` for the whole workspace locally.
  - Set `.cargo/config.toml` `[build] jobs = 2`.
  - Before the first build of each session, check free memory (`free -m`). Stop if less than 3 GB is available.
- **Clean code:**
  - One responsibility per file.
  - Types live in `types/`, constants in `constants/`.
  - Logic lives in `impl` blocks on small structs ("services"), not free functions scattered through files.
  - No duplicated logic.
- **No floating point** for money or durations. Use `rust_decimal::Decimal`.
- **Money rounding:** round once, at the end, half away from zero (`RoundingStrategy::MidpointAwayFromZero`).
  - Currency decimals: USD 2, EUR 2, IRT 0.
- **Money format** (no space after the symbol):
  - USD: `$2,703.10`
  - EUR: `€2,703.10`
  - IRT: `187,137,931 IRT`
- **Duration format** `H:MM`: hours not padded, minutes two digits. Examples: `150:45`, `0:00`, `2:05`.
- **Week, weekdays and dates:**
  - The week starts on Monday.
  - Weekdays are Monday to Friday.
  - Every date is a local calendar date.
  - An entry belongs to the local date it starts on.
- **Entry duration:** whole minutes = `(end_ms − start_ms) / 60000`, rounded half up.
- **Rounding setting** (`Off | 5 | 15 | 30`): rounds each entry's minutes to the nearest step, half up. It applies only to reports, never to stored data.
- **Group labels:**
  - Entries with no project: `No project`, color `#8A949B`.
  - Entries with no tag (tag grouping): `(no tag)`.
  - Entries with an empty description (description grouping): `(no description)`.
- **Pay** follows spec 7.3 exactly:
  - It always uses the current settings.
  - It is calculated once over the whole period.
  - The salary follows the filters: `W` is filtered, `R` is never filtered.
- **Running entries** (no end time) are never part of a report.

## Review Focus

1. **Time zones:** an entry that starts late in the evening UTC but after midnight local time (for example at UTC+03:30) must be counted on the local date. Test in Task 8.
2. **Periods with zero required minutes** (a weekend-only period, or a month override of 0 hours): pay must not divide by zero, and weekend work counts as overtime. Test in Task 6.
3. **A running entry must not be counted in reports**, and starting a timer while one runs must leave exactly one open entry. Tests in Tasks 8 and 13.
4. **Very large IRT amounts** (for example a 9,000,000,000 IRT salary) must not overflow and must format with thousands separators. Test in Task 3.
5. **Deleting:**
   - deleting a project that has entries is refused with a clear error;
   - deleting a tag removes it from its entries, and the entries survive.

   Tests in Task 12.

---

## File structure

```
Cargo.toml                                   workspace (members: crates/*)
rust-toolchain.toml
.cargo/config.toml                           [build] jobs = 2
.gitignore                                   target/, node_modules/, dist/, *.db
LICENSE                                      MIT
.github/workflows/ci.yml                     fmt, clippy, tests (Rust only for now)
crates/tallyhour-core/
  Cargo.toml
  src/lib.rs                                 module declarations and re-exports
  src/constants/mod.rs                       labels, colors, defaults, limits
  src/types/mod.rs
  src/types/ids.rs                           ProjectId, TagId, EntryId
  src/types/project.rs                       Project
  src/types/tag.rs                           Tag
  src/types/entry.rs                         TimeEntry, EntryDraft
  src/types/currency.rs                      Currency
  src/types/settings.rs                      Settings, PayMode, Overtime, Rounding, ThemeChoice, TrackingSettings
  src/types/period.rs                        Period, YearMonth, PresetKind
  src/types/pay.rs                           PayBreakdown
  src/types/report.rs                        ReportFilter, ProjectFilter, TagFilter, BillableFilter, GroupBy, ReportRow, Group, WeeklyMatrix, ChartSeries, ChartBucket, Report
  src/types/error.rs                         CoreError
  src/zone.rs                                LocalZone trait, SystemZone, FixedOffsetZone
  src/calendar.rs                            WorkCalendar
  src/duration.rs                            DurationFormat
  src/money.rs                               MoneyFormat
  src/rounding.rs                            impl Rounding
  src/required.rs                            RequiredHours
  src/pay.rs                                 PayCalculator
  src/period.rs                              PeriodPresets, impl Period (shift, label)
  src/report/mod.rs
  src/report/rows.rs                         ReportRows
  src/report/grouping.rs                     Grouper
  src/report/weekly.rs                       WeeklyBuilder
  src/report/chart.rs                        ChartBuilder
  src/report/builder.rs                      ReportBuilder, ReportInput
  tests/duration.rs  tests/calendar.rs  tests/money.rs  tests/settings.rs
  tests/required.rs  tests/pay.rs  tests/period.rs  tests/report_rows.rs
  tests/grouping.rs  tests/weekly_chart.rs  tests/report_builder.rs
  tests/support/mod.rs                       fixtures shared by the report tests
crates/tallyhour-store/
  Cargo.toml
  migrations/0001_init.sql
  src/lib.rs
  src/error.rs                               StoreError
  src/database.rs                            Database (open, open_in_memory, migrate)
  src/repos/mod.rs
  src/repos/projects.rs                      ProjectRepo
  src/repos/tags.rs                          TagRepo
  src/repos/entries.rs                       EntryRepo
  src/repos/settings.rs                      SettingsRepo
  src/repos/month_overrides.rs               MonthOverrideRepo
  tests/projects_tags.rs  tests/entries.rs  tests/settings_overrides.rs
```

Test runs: `cargo test -p <crate> --test <file> -- --test-threads=1`.

---

### Task 1: Workspace scaffold, CI and duration formatting

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `.gitignore`, `LICENSE`, `.github/workflows/ci.yml`
- Create: `crates/tallyhour-core/Cargo.toml`, `src/lib.rs`, `src/constants/mod.rs`, `src/duration.rs`
- Test: `crates/tallyhour-core/tests/duration.rs`

**Interfaces:**
- Produces: `DurationFormat::hm(minutes: i64) -> String`, and `DurationFormat::parts(minutes: i64) -> DurationParts { hours: i64, minutes: i64 }` (used by the KPI tiles later).
- Produces the constants:
  - `NO_PROJECT_LABEL = "No project"`
  - `NO_PROJECT_COLOR = "#8A949B"`
  - `NO_TAG_LABEL = "(no tag)"`
  - `NO_DESCRIPTION_LABEL = "(no description)"`
  - `DEFAULT_REQUIRED_HOURS: u32 = 145`
  - `CHART_DAILY_MAX_DAYS: i64 = 62`

- [ ] **Step 1: Scaffold the workspace.**
  - `Cargo.toml` with `[workspace] members = ["crates/*"]`, `resolver = "2"`.
  - `[workspace.package]` with `edition = "2021"` and `license = "MIT"`.
  - `[workspace.dependencies]` holds the pinned versions of `chrono` (`default-features = false`, features `["std", "clock", "serde"]`), `rust_decimal` (features `["serde-str"]`), `rust_decimal_macros`, `serde` (feature `derive`), `serde_json`, `thiserror` and `rusqlite` (feature `bundled`).
  - `rust-toolchain.toml` and `.cargo/config.toml` as in Global Constraints.
  - The MIT `LICENSE`, with copyright "2026 Tallyhour contributors".
- [ ] **Step 2: Add CI.** `.github/workflows/ci.yml` runs on push and pull_request, on `ubuntu-latest`, with three jobs:
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace` (CI only)
- [ ] **Step 3: Write the failing test.**

```rust
use tallyhour_core::duration::{DurationFormat, DurationParts};

#[test]
fn formats_hours_and_minutes() {
    assert_eq!(DurationFormat::hm(9045), "150:45");
    assert_eq!(DurationFormat::hm(0), "0:00");
    assert_eq!(DurationFormat::hm(125), "2:05");
    assert_eq!(DurationFormat::hm(-30), "0:00"); // negatives clamp to zero, as in the mockup
}

#[test]
fn splits_into_parts() {
    assert_eq!(DurationFormat::parts(9045), DurationParts { hours: 150, minutes: 45 });
}
```

- [ ] **Step 4: Run it.** `cargo test -p tallyhour-core --test duration -- --test-threads=1`. Expected: it fails to compile (no `duration` module).
- [ ] **Step 5: Implement.** In `src/duration.rs`, implement `pub struct DurationFormat;` with `hm` and `parts`, and `#[derive(Debug, PartialEq, Eq, Clone, Copy)] pub struct DurationParts`. Declare the modules in `lib.rs`.
- [ ] **Step 6: Run it again.** Same command. Expected: PASS.
- [ ] **Step 7: Run the lint locally.** `cargo fmt --all --check && cargo clippy -p tallyhour-core --all-targets -- -D warnings`. Expected: clean.
- [ ] **Step 8: Commit.** `git add -A && git commit -m "chore: scaffold workspace, CI and duration formatting"`

---

### Task 2: Calendar, year-month and local time zone

**Files:**
- Create: `src/types/mod.rs`, `src/types/period.rs` (only `YearMonth` and `Period` for now), `src/types/error.rs`, `src/zone.rs`, `src/calendar.rs`
- Test: `crates/tallyhour-core/tests/calendar.rs`

**Interfaces:**
- Produces `YearMonth`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)] pub struct YearMonth { pub year: i32, pub month: u32 }`
  - Methods: `YearMonth::of(date: NaiveDate) -> YearMonth`, `first_day()`, `last_day()`, `next()`, and `Display`/`FromStr` in the form `"2026-11"`.
- Produces `Period`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] pub struct Period { pub start: NaiveDate, pub end: NaiveDate }` (both ends inclusive)
  - `Period::new(start, end) -> Result<Period, CoreError>`. It errors when `end < start`.
  - Methods: `days() -> i64`, `contains(date) -> bool`, `months() -> Vec<YearMonth>`.
- Produces `CoreError` (thiserror): `InvalidPeriod`, `InvalidSettings(String)`, `InvalidYearMonth(String)`.
- Produces the `LocalZone` trait and its implementations:
  - `pub trait LocalZone { fn local(&self, utc_ms: i64) -> NaiveDateTime; }`
  - `SystemZone` uses `chrono::Local`.
  - `FixedOffsetZone::new(offset_minutes: i32)`.
- Produces `WorkCalendar`, a unit struct with:
  - `is_weekday(date) -> bool`
  - `weekdays_in_month(ym) -> u32`
  - `weekdays_in(period, ym) -> u32` (weekdays of `ym` that fall inside `period`)
  - `weekdays_in_period(period) -> u32`
  - `monday_of(date) -> NaiveDate`

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn counts_weekdays_per_month() {
    assert_eq!(WorkCalendar::weekdays_in_month(YearMonth { year: 2026, month: 11 }), 21);
    assert_eq!(WorkCalendar::weekdays_in_month(YearMonth { year: 2026, month: 12 }), 23);
}

#[test]
fn counts_weekdays_of_a_month_inside_a_period() {
    let p = Period::new(d(2026, 11, 2), d(2026, 11, 6)).unwrap();
    assert_eq!(WorkCalendar::weekdays_in(&p, YearMonth { year: 2026, month: 11 }), 5);
    let span = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    assert_eq!(span.months(), vec![YearMonth { year: 2026, month: 11 }, YearMonth { year: 2026, month: 12 }]);
}

#[test]
fn monday_of_a_sunday_is_the_previous_monday() {
    assert_eq!(WorkCalendar::monday_of(d(2026, 12, 13)), d(2026, 12, 7));
}

#[test]
fn fixed_zone_moves_late_utc_to_next_local_day() {
    // 2026-11-10 22:00 UTC is 2026-11-11 01:30 at UTC+03:30
    let zone = FixedOffsetZone::new(210);
    let utc = Utc.with_ymd_and_hms(2026, 11, 10, 22, 0, 0).unwrap().timestamp_millis();
    assert_eq!(zone.local(utc).date(), d(2026, 11, 11));
}

#[test]
fn rejects_reversed_period() {
    assert!(Period::new(d(2026, 11, 2), d(2026, 11, 1)).is_err());
    assert_eq!("2026-11".parse::<YearMonth>().unwrap(), YearMonth { year: 2026, month: 11 });
    assert!("2026-13".parse::<YearMonth>().is_err());
}
```

  (`d(y, m, d)` is a local helper for `NaiveDate::from_ymd_opt(..).unwrap()`.)
- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test calendar -- --test-threads=1`. Expected: they fail to compile.
- [ ] **Step 3: Implement** the types, `zone.rs` and `calendar.rs` with the signatures above.
- [ ] **Step 4: Run them again.** Same command. Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -am "feat(core): calendar, periods and local zone"` (add the new files first).

---

### Task 3: Currency, money formatting and rounding

**Files:**
- Create: `src/types/currency.rs`, `src/money.rs`, `src/rounding.rs`, and `Rounding` in `src/types/settings.rs`
- Test: `crates/tallyhour-core/tests/money.rs`

**Interfaces:**
- Produces `Currency`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "UPPERCASE")] pub enum Currency { Usd, Eur, Irt }`
  - Methods: `decimals() -> u32` (2, 2, 0) and `code() -> &'static str`.
- Produces `MoneyFormat`:
  - `MoneyFormat::round(amount: Decimal, currency: Currency) -> Decimal`: half away from zero, to the currency's decimals.
  - `MoneyFormat::format(amount: Decimal, currency: Currency) -> String`: rounds first.
- Produces `Rounding`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum Rounding { Off, Min5, Min15, Min30 }`
  - Serde names: `"off"`, `"5"`, `"15"`, `"30"` (use `#[serde(rename = "5")]`).
  - `impl Rounding { pub fn apply(&self, minutes: i64) -> i64 }`

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn formats_each_currency() {
    assert_eq!(MoneyFormat::format(dec!(2703.1034), Currency::Usd), "$2,703.10");
    assert_eq!(MoneyFormat::format(dec!(2703.105), Currency::Eur), "€2,703.11");
    assert_eq!(MoneyFormat::format(dec!(187137931.03), Currency::Irt), "187,137,931 IRT");
    assert_eq!(MoneyFormat::format(dec!(0), Currency::Usd), "$0.00");
}

#[test]
fn huge_irt_amounts_do_not_overflow() {
    assert_eq!(MoneyFormat::format(dec!(9000000000) * dec!(12), Currency::Irt), "108,000,000,000 IRT");
}

#[test]
fn rounds_half_away_from_zero() {
    assert_eq!(MoneyFormat::round(dec!(0.005), Currency::Usd), dec!(0.01));
    assert_eq!(MoneyFormat::round(dec!(1241379.5), Currency::Irt), dec!(1241380));
}

#[test]
fn rounds_entry_minutes_to_nearest_step_half_up() {
    assert_eq!(Rounding::Off.apply(52), 52);
    assert_eq!(Rounding::Min15.apply(52), 45);
    assert_eq!(Rounding::Min15.apply(53), 60);   // 52.5 boundary: 53 is past it
    assert_eq!(Rounding::Min5.apply(2), 0);
    assert_eq!(Rounding::Min30.apply(15), 30);  // exact half rounds up
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test money -- --test-threads=1`. Expected: they fail to compile.
- [ ] **Step 3: Implement.**
  - Thousands grouping is done by hand on the integer part (no locale crate).
  - Negative amounts print as `-$5.00`, `-€5.00` and `-5 IRT`.
- [ ] **Step 4: Run them again.** Same command. Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): currency formatting and entry rounding"`

---

### Task 4: Settings types, defaults and validation

**Files:**
- Modify: `src/types/settings.rs`
- Test: `crates/tallyhour-core/tests/settings.rs`

**Interfaces:**
- Produces the settings types (all `Debug, Clone, PartialEq, Serialize, Deserialize`):

```rust
pub enum PayMode { Monthly, Hourly }                      // serde: "monthly" | "hourly"
pub enum Overtime { X1, X1_25, X1_5, X2, Unpaid }         // serde: "1" | "1.25" | "1.5" | "2" | "0"
pub enum ThemeChoice { System, Dark, Light }              // serde lowercase
pub struct TrackingSettings {
    pub idle_prompt: bool, pub idle_minutes: u32,         // true, 10
    pub start_reminder: bool, pub reminder_time: NaiveTime, // true, 09:30
    pub long_timer_warning: bool, pub long_timer_hours: u32, // true, 10
    pub show_in_top_bar: bool,                             // true
}
#[serde(default)]
pub struct Settings {
    pub pay_mode: PayMode,                // Monthly
    pub currency: Currency,               // Usd
    pub amount: Decimal,                  // 0 (salary per month, or rate per hour)
    pub required_hours_default: u32,      // 145
    pub overtime: Overtime,               // X1
    pub deduct_missing: bool,             // true
    pub rounding: Rounding,               // Off
    pub your_name: String,                // ""
    pub manager_name: String,             // ""
    pub tracking: TrackingSettings,
    pub theme: ThemeChoice,               // System
}
```

- Methods:
  - `Overtime::factor() -> Decimal` returns 1, 1.25, 1.5, 2 and 0.
  - `Settings::validate(&self) -> Result<(), CoreError>` returns `InvalidSettings` when any of these holds:
    - `amount < 0`
    - `required_hours_default == 0` or `> 744`
    - `idle_minutes == 0`
    - `long_timer_hours == 0`

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn defaults_match_spec() {
    let s = Settings::default();
    assert_eq!(s.required_hours_default, 145);
    assert_eq!(s.pay_mode, PayMode::Monthly);
    assert!(s.deduct_missing);
    assert_eq!(s.overtime.factor(), dec!(1));
    assert_eq!(s.tracking.reminder_time, NaiveTime::from_hms_opt(9, 30, 0).unwrap());
}

#[test]
fn missing_fields_fall_back_to_defaults_when_deserializing() {
    let s: Settings = serde_json::from_str(r#"{"currency":"IRT","amount":"180000000"}"#).unwrap();
    assert_eq!(s.currency, Currency::Irt);
    assert_eq!(s.amount, dec!(180000000));
    assert_eq!(s.required_hours_default, 145);
}

#[test]
fn rejects_zero_required_hours_and_negative_amount() {
    let mut s = Settings::default();
    s.required_hours_default = 0;
    assert!(s.validate().is_err());
    let mut s = Settings::default();
    s.amount = dec!(-1);
    assert!(s.validate().is_err());
    assert!(Settings::default().validate().is_ok());
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test settings -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** the types and `Default`s with the values in the comments above, plus `validate`.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): settings with defaults and validation"`

---

### Task 5: Required hours

**Files:**
- Create: `src/required.rs`
- Test: `crates/tallyhour-core/tests/required.rs`

**Interfaces:**
- Consumes: `WorkCalendar`, `Period`, `YearMonth` (Task 2).
- Produces `RequiredHours`:
  - `pub struct RequiredHours { default_hours: u32, overrides: BTreeMap<YearMonth, u32> }`
  - `RequiredHours::new(default_hours: u32, overrides: BTreeMap<YearMonth, u32>)`
  - `month_hours(ym) -> u32`: the override if set, otherwise the default.
  - `month_minutes(ym) -> Decimal`
  - `period_minutes(period) -> Decimal`
  - `day_target_minutes(date) -> Decimal`: 0 on weekends.

`period_minutes` sums over each month the period touches: `month_hours × 60 × weekdays_in(period, ym) ÷ weekdays_in_month(ym)`. Keep it as an exact `Decimal`.

- [ ] **Step 1: Write the failing tests.**

```rust
fn req(overrides: &[(i32, u32, u32)]) -> RequiredHours {
    RequiredHours::new(145, overrides.iter().map(|&(y, m, h)| (YearMonth { year: y, month: m }, h)).collect())
}

#[test]
fn full_month_gives_exact_required_hours() {
    let nov = Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(req(&[]).period_minutes(&nov), dec!(8700));
}

#[test]
fn override_replaces_default_for_that_month_only() {
    let r = req(&[(2026, 12, 120)]);
    let nov_dec = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    assert_eq!(r.month_hours(YearMonth { year: 2026, month: 12 }), 120);
    assert_eq!(r.period_minutes(&nov_dec), dec!(15900)); // 145h + 120h
}

#[test]
fn partial_month_is_weekday_share() {
    let week = Period::new(d(2026, 11, 2), d(2026, 11, 6)).unwrap(); // 5 of 21 weekdays
    let got = req(&[]).period_minutes(&week);
    assert_eq!(got.round_dp(4), (dec!(8700) * dec!(5) / dec!(21)).round_dp(4));
    assert_eq!(DurationFormat::hm(got.round().to_i64().unwrap()), "34:31");
}

#[test]
fn weekend_only_period_and_zero_override_give_zero() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    assert_eq!(req(&[]).period_minutes(&weekend), dec!(0));
    let aug = Period::new(d(2026, 8, 1), d(2026, 8, 31)).unwrap();
    assert_eq!(req(&[(2026, 8, 0)]).period_minutes(&aug), dec!(0));
    assert_eq!(req(&[]).day_target_minutes(d(2026, 11, 7)), dec!(0));
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test required -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `RequiredHours`.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): required hours with month overrides"`

---

### Task 6: Pay calculator

**Files:**
- Create: `src/types/pay.rs`, `src/pay.rs`
- Test: `crates/tallyhour-core/tests/pay.rs`

**Interfaces:**
- Consumes: `Settings`, `Overtime`, `Currency` (Task 4), `RequiredHours` (Task 5), `Period`, `WorkCalendar`, `MoneyFormat` (Task 3).
- Produces `PayBreakdown`:

```rust
pub struct PayBreakdown {
    pub mode: PayMode,
    pub currency: Currency,
    pub worked_minutes: i64,          // W
    pub required_minutes: Decimal,    // R (exact)
    pub difference_minutes: Decimal,  // W − R (negative = missing)
    pub hourly_rate: Decimal,         // rounded to currency
    pub regular_pay: Decimal,         // rounded to currency
    pub overtime_minutes: Decimal,    // max(0, W − R)
    pub overtime_factor: Decimal,
    pub overtime_pay: Decimal,        // rounded to currency
    pub total: Decimal,               // rounded once from exact regular + exact overtime
}
```

- Produces `PayCalculator::calculate(settings: &Settings, required: &RequiredHours, period: &Period, worked_minutes: i64) -> PayBreakdown`.

The algorithm, which the tests alone do not fully pin down:

```
R = required.period_minutes(period)
monthly:
  S = Σ_months amount × weekdays_in(period, ym) / weekdays_in_month(ym)
  rate = if R > 0 { S / (R/60) } else { amount / required_hours_default }
  regular = if deduct_missing { rate × min(W,R)/60 } else { S }
hourly:
  rate = amount
  regular = rate × min(W,R)/60
overtime = max(0, W−R)/60 × rate × factor
total = round(regular_exact + overtime_exact); other money fields are rounded individually
```

- [ ] **Step 1: Write the failing tests.** Use these helpers: `nov()` = Nov 1–30 2026, and `monthly(amount, currency)` / `hourly(amount)`, which build `Settings`.

```rust
#[test]
fn mockup_november_statement() {
    let p = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &req145(), &nov(), 9045);
    assert_eq!(p.required_minutes, dec!(8700));
    assert_eq!(p.difference_minutes, dec!(345));
    assert_eq!(p.hourly_rate, dec!(17.93));
    assert_eq!(p.regular_pay, dec!(2600.00));
    assert_eq!(p.overtime_pay, dec!(103.10));
    assert_eq!(p.total, dec!(2703.10));
}

#[test]
fn overtime_multiplier_applies() {
    let mut s = monthly(dec!(2600), Currency::Usd); s.overtime = Overtime::X1_5;
    assert_eq!(PayCalculator::calculate(&s, &req145(), &nov(), 9045).total, dec!(2754.66));
    s.overtime = Overtime::Unpaid;
    assert_eq!(PayCalculator::calculate(&s, &req145(), &nov(), 9045).total, dec!(2600.00));
}

#[test]
fn missing_hours_deducted_only_when_enabled() {
    let mut s = monthly(dec!(2600), Currency::Usd);
    assert_eq!(PayCalculator::calculate(&s, &req145(), &nov(), 8100).total, dec!(2420.69));
    s.deduct_missing = false;
    assert_eq!(PayCalculator::calculate(&s, &req145(), &nov(), 8100).total, dec!(2600.00));
}

#[test]
fn hourly_mode() {
    let mut s = hourly(dec!(20)); s.overtime = Overtime::X1_25;
    let p = PayCalculator::calculate(&s, &req145(), &nov(), 9045);
    assert_eq!(p.regular_pay, dec!(2900.00));
    assert_eq!(p.overtime_pay, dec!(143.75));
    assert_eq!(p.total, dec!(3043.75));
}

#[test]
fn irt_matches_mockup() {
    let p = PayCalculator::calculate(&monthly(dec!(180000000), Currency::Irt), &req145(), &nov(), 9045);
    assert_eq!(p.hourly_rate, dec!(1241379));
    assert_eq!(p.total, dec!(187137931));
}

#[test]
fn two_months_with_override_are_settled_as_one_period() {
    let r = RequiredHours::new(145, [(YearMonth { year: 2026, month: 12 }, 120)].into());
    let p = Period::new(d(2026, 11, 1), d(2026, 12, 31)).unwrap();
    let pay = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &r, &p, 16000);
    assert_eq!(pay.required_minutes, dec!(15900));
    assert_eq!(pay.hourly_rate, dec!(19.62));
    assert_eq!(pay.total, dec!(5232.70));
}

#[test]
fn weekend_only_period_pays_all_work_as_overtime() {
    let weekend = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    let p = PayCalculator::calculate(&monthly(dec!(2600), Currency::Usd), &req145(), &weekend, 120);
    assert_eq!(p.required_minutes, dec!(0));
    assert_eq!(p.regular_pay, dec!(0.00));
    assert_eq!(p.overtime_pay, dec!(35.86));
}

#[test]
fn zero_hour_month_without_deduction_still_pays_salary() {
    let r = RequiredHours::new(145, [(YearMonth { year: 2026, month: 8 }, 0)].into());
    let aug = Period::new(d(2026, 8, 1), d(2026, 8, 31)).unwrap();
    let mut s = monthly(dec!(2600), Currency::Usd); s.deduct_missing = false;
    assert_eq!(PayCalculator::calculate(&s, &r, &aug, 0).total, dec!(2600.00));
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test pay -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `PayCalculator::calculate` with the algorithm above.
- [ ] **Step 4: Run them again.** Expected: all 8 pass.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): pay calculator"`

---

### Task 7: Period presets, shifting and labels

**Files:**
- Modify: `src/types/period.rs` (add `PresetKind`)
- Create: `src/period.rs`
- Test: `crates/tallyhour-core/tests/period.rs`

**Interfaces:**
- Produces `PresetKind`, an enum with serde in camelCase: `Today, Yesterday, ThisWeek, LastWeek, ThisMonth, LastMonth, Last30Days, ThisYear, LastYear`.
- Produces `PeriodPresets::resolve(kind: PresetKind, today: NaiveDate) -> Period` and `PeriodPresets::all() -> [PresetKind; 9]`, in the order above.
- Produces `Period::shift(&self, direction: i32) -> Period` and `Period::label(&self) -> String`.

Shifting:
- When the period is whole months (it starts on the 1st and ends on its month's last day), it moves by its own number of months.
- Otherwise it moves by its own length in days.

Labels:
- one day: `"Dec 13, 2026"`
- same year: `"Nov 1 – Nov 30, 2026"`
- across years: `"Dec 1, 2026 – Jan 31, 2027"`

The separator is an en dash with spaces around it.

- [ ] **Step 1: Write the failing tests.** Use today = `2026-12-13`, a Sunday.

```rust
#[test]
fn resolves_presets() {
    let t = d(2026, 12, 13);
    assert_eq!(PeriodPresets::resolve(PresetKind::ThisWeek, t), per(d(2026, 12, 7), d(2026, 12, 13)));
    assert_eq!(PeriodPresets::resolve(PresetKind::LastWeek, t), per(d(2026, 11, 30), d(2026, 12, 6)));
    assert_eq!(PeriodPresets::resolve(PresetKind::LastMonth, t), per(d(2026, 11, 1), d(2026, 11, 30)));
    assert_eq!(PeriodPresets::resolve(PresetKind::Last30Days, t), per(d(2026, 11, 14), d(2026, 12, 13)));
    assert_eq!(PeriodPresets::resolve(PresetKind::Yesterday, t), per(d(2026, 12, 12), d(2026, 12, 12)));
    assert_eq!(PeriodPresets::resolve(PresetKind::LastYear, t), per(d(2025, 1, 1), d(2025, 12, 31)));
}

#[test]
fn shifts_whole_months_by_month_count_and_others_by_length() {
    assert_eq!(per(d(2026, 11, 1), d(2026, 11, 30)).shift(1), per(d(2026, 12, 1), d(2026, 12, 31)));
    assert_eq!(per(d(2026, 11, 1), d(2026, 12, 31)).shift(-1), per(d(2026, 9, 1), d(2026, 10, 31)));
    assert_eq!(per(d(2026, 1, 1), d(2026, 1, 31)).shift(1), per(d(2026, 2, 1), d(2026, 2, 28)));
    assert_eq!(per(d(2026, 11, 3), d(2026, 11, 9)).shift(1), per(d(2026, 11, 10), d(2026, 11, 16)));
}

#[test]
fn labels() {
    assert_eq!(per(d(2026, 12, 13), d(2026, 12, 13)).label(), "Dec 13, 2026");
    assert_eq!(per(d(2026, 11, 1), d(2026, 11, 30)).label(), "Nov 1 – Nov 30, 2026");
    assert_eq!(per(d(2026, 12, 1), d(2027, 1, 31)).label(), "Dec 1, 2026 – Jan 31, 2027");
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test period -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** the presets, `shift` and `label`. Month abbreviations are fixed English (`Jan`…`Dec`); do not use a locale.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): period presets, shift and labels"`

---

### Task 8: Entries, filters and report rows

**Files:**
- Create: `src/types/ids.rs`, `src/types/project.rs`, `src/types/tag.rs`, `src/types/entry.rs`, `src/types/report.rs` (filters and `ReportRow` for now), `src/report/mod.rs`, `src/report/rows.rs`, `tests/support/mod.rs`
- Test: `crates/tallyhour-core/tests/report_rows.rs`

**Interfaces:**
- Produces the ID and entity types:

```rust
pub struct ProjectId(pub i64); pub struct TagId(pub i64); pub struct EntryId(pub i64);   // Copy, Eq, Hash, Ord, serde transparent
pub struct Project { pub id: ProjectId, pub name: String, pub color: String, pub billable_default: bool, pub estimate_minutes: Option<i64>, pub archived: bool }
pub struct Tag { pub id: TagId, pub name: String }
pub struct TimeEntry { pub id: EntryId, pub description: String, pub project_id: Option<ProjectId>, pub billable: bool, pub tag_ids: Vec<TagId>, pub start_utc_ms: i64, pub end_utc_ms: Option<i64> }
pub struct EntryDraft { pub description: String, pub project_id: Option<ProjectId>, pub billable: bool, pub tag_ids: Vec<TagId>, pub start_utc_ms: i64, pub end_utc_ms: Option<i64> }
impl TimeEntry { pub fn minutes(&self) -> Option<i64> }   // None while running; whole minutes, half up
```

- Produces the filter types:

```rust
pub enum ProjectFilter { Any, Only(ProjectId) }
pub enum TagFilter { Any, Only(TagId) }
pub enum BillableFilter { Any, Yes, No }
pub struct ReportFilter { pub project: ProjectFilter, pub tag: TagFilter, pub billable: BillableFilter }  // Default = all Any
```

- Produces `ReportRow`:

```rust
pub struct ReportRow { pub entry_id: EntryId, pub description: String, pub project_id: Option<ProjectId>, pub project_name: String, pub project_color: String,
                       pub tag_names: Vec<String>, pub billable: bool, pub date: NaiveDate, pub start: NaiveTime, pub end: NaiveTime, pub minutes: i64 }
```

- Produces `ReportRows::build(entries: &[TimeEntry], projects: &[Project], tags: &[Tag], period: &Period, filter: &ReportFilter, rounding: Rounding, zone: &dyn LocalZone) -> Vec<ReportRow>`. It:
  - skips running entries;
  - keeps entries whose local start date is in the period and that pass the filter;
  - sets `minutes` to the rounded duration;
  - sorts by date and start, newest first.

- [ ] **Step 1: Write the fixtures.** `tests/support/mod.rs` provides:
  - two projects: `Platform API` (#4C8DFF, id 1) and `Meetings` (#8A949B, id 2);
  - tags `backend` (id 1) and `team` (id 2);
  - `entry(id, project, tags, billable, utc_start, minutes)`, which builds finished entries;
  - `running(..)`, which builds an open entry;
  - `utc(y, m, d, h, min) -> i64`.
- [ ] **Step 2: Write the failing tests.**

```rust
#[test]
fn excludes_running_entries_and_entries_outside_period() {
    let entries = vec![entry(1, Some(1), &[1], true, utc(2026, 11, 3, 9, 0), 90),
                       entry(2, Some(1), &[], true, utc(2026, 10, 31, 9, 0), 60),
                       running(3, Some(1), utc(2026, 11, 4, 9, 0))];
    let rows = build(&entries, ReportFilter::default(), Rounding::Off, &FixedOffsetZone::new(0));
    assert_eq!(rows.iter().map(|r| r.entry_id.0).collect::<Vec<_>>(), vec![1]);
}

#[test]
fn local_date_decides_the_day() {
    // 22:00 UTC on Oct 31 is 01:30 Nov 1 at UTC+03:30, so it is inside November
    let entries = vec![entry(1, Some(1), &[], true, utc(2026, 10, 31, 22, 0), 60)];
    let rows = build(&entries, ReportFilter::default(), Rounding::Off, &FixedOffsetZone::new(210));
    assert_eq!(rows[0].date, d(2026, 11, 1));
    assert_eq!(rows[0].start, NaiveTime::from_hms_opt(1, 30, 0).unwrap());
}

#[test]
fn filters_by_project_tag_and_billable() {
    let entries = vec![entry(1, Some(1), &[1], true, utc(2026, 11, 3, 9, 0), 60),
                       entry(2, Some(2), &[2], false, utc(2026, 11, 3, 11, 0), 30),
                       entry(3, None, &[], false, utc(2026, 11, 3, 12, 0), 15)];
    let only = |f: ReportFilter| build(&entries, f, Rounding::Off, &FixedOffsetZone::new(0)).iter().map(|r| r.entry_id.0).collect::<Vec<_>>();
    assert_eq!(only(ReportFilter { project: ProjectFilter::Only(ProjectId(2)), ..Default::default() }), vec![2]);
    assert_eq!(only(ReportFilter { tag: TagFilter::Only(TagId(1)), ..Default::default() }), vec![1]);
    assert_eq!(only(ReportFilter { billable: BillableFilter::No, ..Default::default() }), vec![3, 2]);
}

#[test]
fn applies_rounding_and_names_missing_project() {
    let entries = vec![entry(1, None, &[], false, utc(2026, 11, 3, 9, 0), 52)];
    let rows = build(&entries, ReportFilter::default(), Rounding::Min15, &FixedOffsetZone::new(0));
    assert_eq!(rows[0].minutes, 45);
    assert_eq!(rows[0].project_name, "No project");
    assert_eq!(rows[0].project_color, "#8A949B");
}
```

  (`build` is a test helper that calls `ReportRows::build` with the fixtures and the period Nov 1–30 2026.)
- [ ] **Step 3: Run them.** `cargo test -p tallyhour-core --test report_rows -- --test-threads=1`. Expected: they fail.
- [ ] **Step 4: Implement** the types, `TimeEntry::minutes` and `ReportRows::build`.
- [ ] **Step 5: Run them again.** Expected: PASS.
- [ ] **Step 6: Commit.** `git add -A && git commit -m "feat(core): entries, filters and report rows"`

---

### Task 9: Grouping

**Files:**
- Create: `src/report/grouping.rs`
- Modify: `src/types/report.rs` (add `GroupBy` and `Group`)
- Test: `crates/tallyhour-core/tests/grouping.rs`

**Interfaces:**
- Produces `GroupBy` (serde lowercase): `Project, Tag, Day, Description`.
- Produces `Group`:
  - `pub struct Group { pub key: String, pub name: String, pub color: Option<String>, pub subtitle: Option<String>, pub minutes: i64, pub entry_count: u32, pub share: Decimal }`
  - `share` = the group's minutes ÷ the total minutes of all rows (0 when the total is 0).
- Produces `Grouper::group(rows: &[ReportRow], by: GroupBy) -> Vec<Group>`.

Rules:
- **Project:** the key is the project id, or `"-"` for no project. The group uses the project's name and color.
- **Tag:** one group per tag, so an entry counts in each of its tags. Untagged entries go to `(no tag)`. The color is `None`.
- **Day:** the key is the ISO date; the name is like `"Tue, Nov 3"`.
- **Description:** the key and name are the description, or `(no description)`. The color is the project's color; the subtitle is the project name.
- **Sorting:** Day groups are sorted by date ascending. All others are sorted by minutes descending, then by name ascending.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn groups_by_project_sorted_by_hours() {
    let g = Grouper::group(&sample_rows(), GroupBy::Project);
    assert_eq!(g.iter().map(|x| (x.name.as_str(), x.minutes, x.entry_count)).collect::<Vec<_>>(),
               vec![("Platform API", 150, 2), ("Meetings", 45, 1), ("No project", 15, 1)]);
    assert_eq!(g[0].share.round_dp(4), (dec!(150) / dec!(210)).round_dp(4));
}

#[test]
fn entry_counts_once_per_tag_and_untagged_go_to_no_tag() {
    let g = Grouper::group(&sample_rows(), GroupBy::Tag);
    assert!(g.iter().any(|x| x.name == "(no tag)"));
    assert_eq!(g.iter().find(|x| x.name == "backend").unwrap().minutes, 150);
}

#[test]
fn day_groups_are_chronological_with_labels() {
    let g = Grouper::group(&sample_rows(), GroupBy::Day);
    assert_eq!(g[0].name, "Tue, Nov 3");
    assert!(g.windows(2).all(|w| w[0].key < w[1].key));
}

#[test]
fn empty_description_gets_placeholder_and_project_subtitle() {
    let g = Grouper::group(&sample_rows(), GroupBy::Description);
    let blank = g.iter().find(|x| x.name == "(no description)").unwrap();
    assert!(blank.subtitle.is_some());
}
```

  `sample_rows()` lives in `tests/support` and holds four rows over Nov 3–4 2026:
  - two `Platform API` rows, 90 and 60 minutes, tagged `backend`;
  - one `Meetings` row, 45 minutes, tagged `team`;
  - one row with no project and no tags, 15 minutes, with an empty description.
- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test grouping -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `Grouper::group`.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): report grouping"`

---

### Task 10: Weekly matrix and chart series

**Files:**
- Create: `src/report/weekly.rs`, `src/report/chart.rs`
- Modify: `src/types/report.rs` (add `WeeklyMatrix`, `WeeklyRow`, `ChartSeries` and `ChartBucket`)
- Test: `crates/tallyhour-core/tests/weekly_chart.rs`

**Interfaces:**
- Produces the weekly types:

```rust
pub struct WeeklyMatrix { pub columns: Vec<WeekColumn>, pub rows: Vec<WeeklyRow>, pub totals: Vec<i64>, pub total: i64 }
pub struct WeekColumn { pub start: NaiveDate, pub end: NaiveDate, pub label: String }
pub struct WeeklyRow { pub group: Group, pub cells: Vec<i64> }
```

- Produces `WeeklyBuilder::build(rows: &[ReportRow], period: &Period, by: GroupBy) -> WeeklyMatrix`.
  - Columns are Monday-to-Sunday weeks, clipped to the period.
  - Labels: `"Nov 1"` for a single day, `"Nov 2–8"` within one month, `"Nov 30–Dec 6"` across months. These use an en dash with no spaces.
  - The rows come from `Grouper::group`, in the same order.
- Produces the chart types:

```rust
pub struct ChartSeries { pub daily: bool, pub buckets: Vec<ChartBucket>, pub target_line_minutes: Decimal, pub max_minutes: Decimal }
pub struct ChartBucket { pub label: String, pub minutes: i64, pub target_minutes: Decimal, pub weekend: bool, pub met: bool }
```

- Produces `ChartBuilder::build(rows: &[ReportRow], period: &Period, required: &RequiredHours) -> ChartSeries`.
  - It uses daily buckets when `period.days() <= CHART_DAILY_MAX_DAYS`, otherwise monthly buckets.
  - Daily: label `"Nov 3"`, target = `day_target_minutes`.
  - Monthly: label `"Nov 2026"`, target = that month's required minutes within the period.
  - `met` = `minutes >= target`. Weekend buckets have target 0, so they are always met.
  - `target_line_minutes`:
    - daily: R ÷ weekdays in the period (0 if there are none);
    - monthly: R ÷ number of months.
  - `max_minutes` = max(target line × 1.3, 60, largest bucket).

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn november_week_columns_match_mockup() {
    let m = WeeklyBuilder::build(&sample_rows(), &nov(), GroupBy::Project);
    assert_eq!(m.columns.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(),
               vec!["Nov 1", "Nov 2–8", "Nov 9–15", "Nov 16–22", "Nov 23–29", "Nov 30"]);
    assert_eq!(m.total, 210);
    assert_eq!(m.totals.iter().sum::<i64>(), 210);
    assert_eq!(m.rows[0].group.name, "Platform API");
}

#[test]
fn cross_month_week_label() {
    let p = Period::new(d(2026, 11, 30), d(2026, 12, 6)).unwrap();
    assert_eq!(WeeklyBuilder::build(&[], &p, GroupBy::Project).columns[0].label, "Nov 30–Dec 6");
}

#[test]
fn daily_chart_for_a_month() {
    let c = ChartBuilder::build(&sample_rows(), &nov(), &RequiredHours::new(145, Default::default()));
    assert!(c.daily);
    assert_eq!(c.buckets.len(), 30);
    assert_eq!(c.buckets[2].label, "Nov 3");
    assert!(c.buckets[0].weekend && c.buckets[0].met); // Nov 1 is a Sunday
    assert_eq!(c.target_line_minutes.round_dp(2), (dec!(8700) / dec!(21)).round_dp(2));
}

#[test]
fn monthly_chart_for_long_periods() {
    let year = Period::new(d(2026, 1, 1), d(2026, 12, 31)).unwrap();
    let c = ChartBuilder::build(&[], &year, &RequiredHours::new(145, Default::default()));
    assert!(!c.daily);
    assert_eq!(c.buckets.len(), 12);
    assert_eq!(c.buckets[10].label, "Nov 2026");
    assert_eq!(c.buckets[10].target_minutes, dec!(8700));
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test weekly_chart -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** both builders.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(core): weekly matrix and chart series"`

---

### Task 11: Report builder

**Files:**
- Create: `src/report/builder.rs`
- Modify: `src/types/report.rs` (add `Report`)
- Test: `crates/tallyhour-core/tests/report_builder.rs`

**Interfaces:**
- Consumes every earlier task.
- Produces `ReportInput` and `Report`:

```rust
pub struct ReportInput<'a> { pub entries: &'a [TimeEntry], pub projects: &'a [Project], pub tags: &'a [Tag], pub settings: &'a Settings,
                             pub required: &'a RequiredHours, pub period: Period, pub filter: ReportFilter, pub group_by: GroupBy, pub zone: &'a dyn LocalZone }
pub struct Report { pub period: Period, pub filter: ReportFilter, pub group_by: GroupBy, pub rows: Vec<ReportRow>, pub worked_minutes: i64,
                    pub pay: PayBreakdown, pub groups: Vec<Group>, pub group_values: Vec<Decimal>, pub weekly: WeeklyMatrix, pub chart: ChartSeries }
```

- Produces `ReportBuilder::build(input: &ReportInput) -> Report`.
  - `worked_minutes` = the sum of the filtered, rounded rows.
  - `pay` = `PayCalculator::calculate(settings, required, &period, worked_minutes)`, so the salary follows the filters.
  - `group_values[i]` = `groups[i].minutes / 60 × pay.hourly_rate`, rounded to the currency.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn november_report_end_to_end() {
    // 42 entries (two per November weekday) summing 9045 minutes, generated in tests/support (see fixture note below)
    let r = ReportBuilder::build(&input(&november_entries(), ReportFilter::default()));
    assert_eq!(r.worked_minutes, 9045);
    assert_eq!(r.pay.total, dec!(2703.10));
    assert_eq!(r.groups.len(), r.group_values.len());
}

#[test]
fn salary_follows_filters_against_unfiltered_required() {
    let only_meetings = ReportFilter { project: ProjectFilter::Only(ProjectId(2)), ..Default::default() };
    let r = ReportBuilder::build(&input(&november_entries(), only_meetings));
    assert!(r.worked_minutes < 9045);
    assert_eq!(r.pay.required_minutes, dec!(8700));
    assert!(r.pay.difference_minutes < dec!(0));
}

#[test]
fn group_value_is_hours_times_effective_rate() {
    let r = ReportBuilder::build(&input(&november_entries(), ReportFilter::default()));
    let expect = MoneyFormat::round(Decimal::from(r.groups[0].minutes) / dec!(60) * r.pay.hourly_rate, Currency::Usd);
    assert_eq!(r.group_values[0], expect);
}
```

  **Fixture note:** `november_entries()` generates deterministic entries in `tests/support`. Each of the 21 November weekdays gets a 9:00 entry on Platform API, then a Meetings entry. The minutes are chosen so that the total is exactly 9045: 20 days of 430 minutes and one day of 445.
- [ ] **Step 2: Run them.** `cargo test -p tallyhour-core --test report_builder -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `ReportBuilder::build`.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Lint the core crate.** `cargo clippy -p tallyhour-core --all-targets -- -D warnings && cargo fmt --all --check`. Expected: clean.
- [ ] **Step 6: Commit.** `git add -A && git commit -m "feat(core): report builder"`

---

### Task 12: Store — database, migrations, projects and tags

**Files:**
- Create: `crates/tallyhour-store/Cargo.toml`, `migrations/0001_init.sql`, `src/lib.rs`, `src/error.rs`, `src/database.rs`, `src/repos/mod.rs`, `src/repos/projects.rs`, `src/repos/tags.rs`
- Test: `crates/tallyhour-store/tests/projects_tags.rs`

**Interfaces:**
- Consumes `Project`, `Tag`, `ProjectId` and `TagId` from `tallyhour-core`.
- Produces `Database`:
  - `pub struct Database { conn: rusqlite::Connection }`
  - `Database::open(path: &Path) -> Result<Database, StoreError>` creates the parent directories, then sets `PRAGMA journal_mode=WAL`, `foreign_keys=ON` and `busy_timeout=5000`.
  - `Database::open_in_memory()`
  - `Database::migrate(&mut self)` runs migrations embedded with `include_str!` and records them in `schema_version`.
  - `Database::conn(&self) -> &Connection`
- Produces `StoreError` (thiserror): `Sqlite(rusqlite::Error)`, `DuplicateName(String)`, `ProjectHasEntries(i64)`, `NotFound`, `Serde(serde_json::Error)`, `Core(CoreError)`.
- Produces `ProjectRepo<'a>` (constructed with `ProjectRepo::new(&Database)`):
  - `create(name, color, billable_default, estimate_minutes) -> Result<Project>`
  - `update(&Project) -> Result<()>`
  - `set_archived(id, bool)`
  - `delete(id)` returns `ProjectHasEntries` when entries reference the project.
  - `list(include_archived: bool) -> Vec<Project>`, ordered by name.
- Produces `TagRepo<'a>`:
  - `create(name) -> Result<Tag>`
  - `delete(id)` cascades to `entry_tags`.
  - `list() -> Vec<Tag>`, ordered by name.

The schema, `0001_init.sql`:

```sql
CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);
CREATE TABLE projects (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, color TEXT NOT NULL,
  billable_default INTEGER NOT NULL DEFAULT 1, estimate_minutes INTEGER, archived INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
CREATE TABLE tags (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE entries (id INTEGER PRIMARY KEY, description TEXT NOT NULL DEFAULT '', project_id INTEGER REFERENCES projects(id) ON DELETE RESTRICT,
  billable INTEGER NOT NULL, start_utc INTEGER NOT NULL, end_utc INTEGER, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
  CHECK (end_utc IS NULL OR end_utc >= start_utc));
CREATE UNIQUE INDEX one_running_entry ON entries((1)) WHERE end_utc IS NULL;
CREATE INDEX entries_start ON entries(start_utc);
CREATE TABLE entry_tags (entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE, PRIMARY KEY (entry_id, tag_id));
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE month_overrides (year_month TEXT PRIMARY KEY, required_hours INTEGER NOT NULL CHECK (required_hours BETWEEN 0 AND 744));
```

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn migrates_and_creates_projects_with_unique_names() {
    let mut db = Database::open_in_memory().unwrap(); db.migrate().unwrap();
    let repo = ProjectRepo::new(&db);
    repo.create("Platform API", "#4C8DFF", true, Some(24000)).unwrap();
    assert!(matches!(repo.create("platform api", "#000000", true, None), Err(StoreError::DuplicateName(_))));
    assert_eq!(repo.list(false).unwrap().len(), 1);
}

#[test]
fn archived_projects_hidden_unless_requested() {
    let db = migrated(); let repo = ProjectRepo::new(&db);
    let p = repo.create("Research", "#2BB3A3", false, None).unwrap();
    repo.set_archived(p.id, true).unwrap();
    assert!(repo.list(false).unwrap().is_empty());
    assert_eq!(repo.list(true).unwrap().len(), 1);
}

#[test]
fn deleting_project_with_entries_is_refused() {
    let db = migrated(); let p = ProjectRepo::new(&db).create("Meetings", "#8A949B", true, None).unwrap();
    insert_finished_entry(&db, Some(p.id), &[]);   // raw SQL helper in the test file
    assert!(matches!(ProjectRepo::new(&db).delete(p.id), Err(StoreError::ProjectHasEntries(_))));
}

#[test]
fn deleting_tag_keeps_entries() {
    let db = migrated(); let t = TagRepo::new(&db).create("backend").unwrap();
    let entry_id = insert_finished_entry(&db, None, &[t.id]);
    TagRepo::new(&db).delete(t.id).unwrap();
    assert_eq!(count(&db, "SELECT COUNT(*) FROM entries WHERE id = ?1", entry_id), 1);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM entry_tags WHERE entry_id = ?1", entry_id), 0);
}

#[test]
fn migrate_twice_is_a_no_op() {
    let mut db = Database::open_in_memory().unwrap(); db.migrate().unwrap(); db.migrate().unwrap();
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-store --test projects_tags -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `Database`, `StoreError` and the two repos.
  - Map a SQLite `UNIQUE` constraint failure to `DuplicateName`.
  - Map a foreign-key `RESTRICT` failure to `ProjectHasEntries`. Check the entry count first, so the error carries the id.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(store): database, migrations, projects and tags"`

---

### Task 13: Store — entries and the running timer

**Files:**
- Create: `src/repos/entries.rs`
- Test: `crates/tallyhour-store/tests/entries.rs`

**Interfaces:**
- Consumes `TimeEntry`, `EntryDraft` and `EntryId` from core, and `Database` from Task 12.
- Produces `EntryRepo<'a>`:
  - `create(&EntryDraft) -> Result<TimeEntry>`. Drafts with no end are rejected here; use `start_timer`.
  - `update(id, &EntryDraft) -> Result<TimeEntry>`
  - `delete(id)`
  - `get(id) -> Result<TimeEntry>`
  - `list_between(from_utc_ms, to_utc_ms) -> Vec<TimeEntry>`: by start, half-open, newest first.
  - `running() -> Option<TimeEntry>`
  - `start_timer(draft: &EntryDraft, now_ms) -> Result<TimeEntry>`: in one transaction, stops any running entry at `now_ms`, then inserts the new open entry starting at `now_ms`.
  - `stop_timer(now_ms) -> Result<Option<TimeEntry>>`
  - `discard_running() -> Result<bool>`

All writes replace `entry_tags` inside the same transaction.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn starting_a_timer_stops_the_previous_one() {
    let db = migrated(); let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Spec"), 1_000_000).unwrap();
    repo.start_timer(&draft("Review"), 4_600_000).unwrap();
    let running = repo.running().unwrap().unwrap();
    assert_eq!(running.description, "Review");
    let all = repo.list_between(0, 10_000_000).unwrap();
    assert_eq!(all.iter().filter(|e| e.end_utc_ms.is_none()).count(), 1);
    assert_eq!(all.iter().find(|e| e.description == "Spec").unwrap().end_utc_ms, Some(4_600_000));
}

#[test]
fn running_timer_survives_reopening_the_file() {
    let dir = tempdir(); let path = dir.join("tallyhour.db");
    { let mut db = Database::open(&path).unwrap(); db.migrate().unwrap(); EntryRepo::new(&db).start_timer(&draft("Spec"), 1_000).unwrap(); }
    let mut db = Database::open(&path).unwrap(); db.migrate().unwrap();
    assert_eq!(EntryRepo::new(&db).running().unwrap().unwrap().description, "Spec");
}

#[test]
fn stop_and_discard() {
    let db = migrated(); let repo = EntryRepo::new(&db);
    repo.start_timer(&draft("Spec"), 0).unwrap();
    let stopped = repo.stop_timer(5_400_000).unwrap().unwrap();
    assert_eq!(stopped.minutes(), Some(90));
    assert!(repo.running().unwrap().is_none());
    repo.start_timer(&draft("Oops"), 6_000_000).unwrap();
    assert!(repo.discard_running().unwrap());
    assert_eq!(repo.list_between(0, 10_000_000).unwrap().len(), 1);
}

#[test]
fn update_replaces_tags_and_rejects_end_before_start() {
    let db = migrated(); let tag = TagRepo::new(&db).create("backend").unwrap();
    let repo = EntryRepo::new(&db);
    let e = repo.create(&finished("Spec", 0, 3_600_000)).unwrap();
    let mut d = finished("Spec", 0, 3_600_000); d.tag_ids = vec![tag.id];
    assert_eq!(repo.update(e.id, &d).unwrap().tag_ids, vec![tag.id]);
    assert!(repo.create(&finished("Bad", 3_600_000, 0)).is_err());
}
```

  `tempdir()` makes a unique folder under `std::env::temp_dir()` using the process id and a counter. Do not add a crate for it.
- [ ] **Step 2: Run them.** `cargo test -p tallyhour-store --test entries -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** `EntryRepo`. Use `conn.unchecked_transaction()` or a `&mut` connection for the transactions.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(store): entries and running timer"`

---

### Task 14: Store — settings and month overrides

**Files:**
- Create: `src/repos/settings.rs`, `src/repos/month_overrides.rs`
- Test: `crates/tallyhour-store/tests/settings_overrides.rs`

**Interfaces:**
- Consumes `Settings`, `RequiredHours` and `YearMonth` from core.
- Produces `SettingsRepo<'a>`:
  - `load() -> Result<Settings>` returns `Settings::default()` when no row exists.
  - `save(&Settings) -> Result<()>` calls `validate()` first, then stores the JSON under key `"app"` (JSON blob with serde defaults; recorded in the spec as the builder's choice).
- Produces `MonthOverrideRepo<'a>`:
  - `set(ym, hours: u32)`, an upsert.
  - `remove(ym)`
  - `list() -> BTreeMap<YearMonth, u32>`
  - `required_hours(default_hours: u32) -> Result<RequiredHours>`

- [ ] **Step 1: Write the failing tests.**

```rust
#[test]
fn settings_default_then_round_trip() {
    let db = migrated(); let repo = SettingsRepo::new(&db);
    assert_eq!(repo.load().unwrap(), Settings::default());
    let mut s = Settings::default(); s.currency = Currency::Irt; s.amount = dec!(180000000); s.your_name = "Sample User".into();
    repo.save(&s).unwrap();
    assert_eq!(repo.load().unwrap(), s);
}

#[test]
fn invalid_settings_are_not_saved() {
    let db = migrated(); let mut s = Settings::default(); s.required_hours_default = 0;
    assert!(SettingsRepo::new(&db).save(&s).is_err());
    assert_eq!(SettingsRepo::new(&db).load().unwrap(), Settings::default());
}

#[test]
fn overrides_feed_required_hours() {
    let db = migrated(); let repo = MonthOverrideRepo::new(&db);
    let dec = YearMonth { year: 2026, month: 12 };
    repo.set(dec, 120).unwrap(); repo.set(dec, 118).unwrap();
    let r = repo.required_hours(145).unwrap();
    assert_eq!(r.month_hours(dec), 118);
    assert_eq!(r.month_hours(YearMonth { year: 2026, month: 11 }), 145);
    repo.remove(dec).unwrap();
    assert!(repo.list().unwrap().is_empty());
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour-store --test settings_overrides -- --test-threads=1`. Expected: they fail.
- [ ] **Step 3: Implement** both repos. Store `year_month` as `"2026-12"` using the `Display`/`FromStr` from Task 2.
- [ ] **Step 4: Run them again.** Expected: PASS.
- [ ] **Step 5: Lint the store crate.** `cargo clippy -p tallyhour-store --all-targets -- -D warnings && cargo fmt --all --check`. Expected: clean.
- [ ] **Step 6: Commit.** `git add -A && git commit -m "feat(store): settings and month overrides"`
- [ ] **Step 7: Push and check CI.** Push the branch and confirm that CI passes (fmt, clippy and the full test suite all run in CI). Pushing requires the owner's go-ahead.
