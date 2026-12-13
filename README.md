# Tallyhour

A desktop time tracker for people who get paid by the hour or by the month and report their hours to a manager. You clock in and out against projects during the month. At the end of the month, Tallyhour turns those hours into a salary statement. The statement shows the required hours, the hours worked, the extra or missing hours, and the salary.

It runs on **Ubuntu (GNOME)** and **macOS**. It keeps all data in a local SQLite file, has no account and no server, and makes no network calls.

![Tallyhour Reports screen in the dark theme](docs/images/preview-reports-dark.png)

<details>
<summary>Time tracker screen</summary>

![Tallyhour Time tracker screen in the dark theme](docs/images/preview-tracker-dark.png)

</details>

> **Status: in development.** The screenshots come from the design mockup. The Rust core is built and tested: required hours, salary calculation, reports and the SQLite store. The desktop app is next. See the [roadmap](#roadmap).

## Features

- **Time tracking.** Start and stop a timer, add entries by hand, continue a past entry, or add time from a calendar week view. The running timer survives closing the window or restarting the computer.
- **Projects and tags.** Each project has a color, a billable default, and an optional hour estimate. Projects can be archived.
- **Pay settings.**
  - Monthly salary or hourly rate.
  - Currencies: USD, EUR and IRT (Toman).
  - Required hours per month (for example 145), with a different number for any month that needs one, such as a holiday month.
  - Overtime paid at 1×, 1.25×, 1.5× or 2×, or not paid.
  - Missing hours deducted from the salary, or not.
  - Rounding of each entry to 5, 15 or 30 minutes.
- **Reports.**
  - Summary, Detailed and Weekly.
  - Any period, from presets or a custom range.
  - Filter by project, tag and billable. Group by project, tag, day or description.
  - A chart of hours per day against the daily target.
- **Exports.** A salary statement or report as PDF, Excel, CSV or JSON, ready to send to your manager.
- **Top bar timer.** The running timer appears in the GNOME top bar or the macOS menu bar, with a small menu to stop it.
- **Clockify import.** Bring in your existing data from a Clockify CSV export.
- **Dark and light themes.**

## How the salary is calculated

- **Monthly salary.** The hourly rate is the salary divided by the month's required hours.
  - Hours above the requirement are paid at the overtime rate.
  - If "deduct missing hours" is on, hours below the requirement are deducted.
- **Hourly rate.** You are paid for the hours you worked, up to the required hours. Hours above that are paid at the overtime rate.

Every amount is calculated with exact fractions and rounded once, so the statement never loses a cent to rounding.

## Tech stack

- [Tauri 2](https://tauri.app) desktop shell.
- Rust core: SQLite through `rusqlite`, plus the pay, report and export logic.
- Svelte and TypeScript user interface.

```
crates/
  tallyhour-core/    pure domain logic: required hours, pay, periods, reports
  tallyhour-store/   SQLite persistence: projects, tags, entries, timer, settings
docs/
  superpowers/specs/ design document
  superpowers/plans/ implementation plans
  mockup/            clickable UI mockup sources
```

## Building from source

You need the Rust toolchain. The version is pinned in `rust-toolchain.toml`.

```bash
cargo build
cargo test -p tallyhour-core --test pay -- --test-threads=1
```

## Roadmap

1. ✅ Core logic and SQLite store
2. App shell, design system and the Time tracker screen
3. Projects, Tags and Settings
4. Reports screen
5. Exports (PDF, Excel, CSV, JSON)
6. Calendar screen
7. Top bar and tray, idle detection and reminders
8. Clockify import, backup and restore
9. Release builds (`.deb`, `.AppImage`, `.dmg`)

## Credits

PDF exports embed Noto Sans (SIL Open Font License 1.1), see crates/tallyhour-export/assets/fonts/OFL.txt.

## License

[MIT](LICENSE)
