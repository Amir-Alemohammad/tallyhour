# Tallyhour — design

Date: 2026-12-13
Status: approved by the owner on 2026-12-13
Visual source of truth: the clickable mockup at https://claude.ai/artifact/7MPeU3X37mC7BJ6smwYmX2 (a copy is kept in `docs/mockup/app.dc.html` and `docs/mockup/tray.dc.html`).

## 1. Intent

Tallyhour is a desktop time tracker, written in Rust, for people who are paid by the month or by the hour and must report their hours to a manager.

The owner's workflow:

1. During the month, clock in and out against projects (with a description, tags and a billable flag).
2. At the end of the month, open Reports, pick the month, and export a statement.
3. Send that statement to the manager, who pays the salary from it.

The app exists to make step 3 trivial and trustworthy. The statement must show:

- the hours that had to be worked in the period (required hours),
- the hours actually worked,
- the extra hours (or missing hours),
- the salary for the period, worked out from the pay settings.

It works like Clockify for the tracking part (timer, manual entries, projects, tags, reports, exports), but without anything team-, client- or invoice-related.

### Who uses it

- The owner, on Ubuntu (GNOME) and macOS.
- Teammates may install it for themselves. Each person runs their own copy with their own local database. There is no server, no sync and no shared data.
- The repository is public on GitHub.

### What success looks like

- At month end, the owner goes from "open the app" to "PDF ready to send" in under a minute.
- The salary number in the export is right, and the owner can see how it was worked out.
- The running timer is always visible in the top bar and survives closing the window or restarting the machine.

## 2. Goals, non-goals, anti-goals

### Goals

- Timer tracking: start, stop, continue a past entry, discard the running entry.
- Manual entries and full editing of past entries.
- A calendar week view for seeing and adding entries.
- Projects (name, color, billable default, optional hour estimate, archive) and tags.
- Pay settings: monthly salary or hourly rate, currency, required hours per month, overtime multiplier, deducting missing hours, rounding.
- Reports: Summary, Detailed and Weekly, for any period, with filters and grouping.
- Exports: PDF, Excel (.xlsx), CSV and JSON, as a salary statement or as a plain report.
- Tray icon with the running timer in the GNOME top bar and the macOS menu bar.
- Optional import of Clockify data (CSV).
- Dark and light themes.

### Non-goals (decided, do not add)

- **Clients.** Removed on purpose. Projects and tags only. The Clockify import ignores its Client column.
- **Timesheet screen.** Removed on purpose. Time is entered with the timer, the tracker's manual mode, or the calendar.
- **Sidebar month-progress card.** Removed on purpose. Month progress lives in Reports.
- **Team features.** No workspaces, no accounts, no sync, no server, no approvals.
- **Invoicing.** No invoices or client billing.
- **Global hotkey.** Not wanted.
- **Persian/Jalali calendar and RTL.** Not for now.
- **Windows.** Not targeted (Tauri would allow it later).

### Anti-goals (failure even if everything "works")

- A salary number that is wrong, or that cannot be explained from the settings and hours shown next to it.
- Losing time entries: a crash, a forced quit or an update must never lose the running timer or saved entries.
- A crowded tray menu. The tray shows only the primary action.
- Default browser form controls (native selects, date and time inputs, checkboxes). Every control follows the app's own style, as in the mockup.

## 3. Constraints

- Platforms: Ubuntu 24.04+ with GNOME, and macOS 13+ (Apple Silicon and Intel).
- Storage: one local SQLite file.
  - Linux: `~/.local/share/tallyhour/tallyhour.db`
  - macOS: `~/Library/Application Support/tallyhour/tallyhour.db`
- Offline only. The app makes no network calls.
- The owner's machine has limited memory: builds and tests run one at a time, never whole suites in parallel (see section 11).
- Clean code is a hard rule: one responsibility per file, types in `types/`, constants in `constants/`, helpers in their own files or classes, small well-named functions, no duplicated logic.
- Conventions follow the owner's existing Tauri project, Dropify: pnpm, exact-pinned dependency versions, a `rust-toolchain.toml`, `rusqlite` with the bundled SQLite, Rust types exported to TypeScript with `ts-rs`, MIT license.

## 4. Approaches considered

All three use Tauri 2 with the same Rust core (database, pay math, reports, exports, tray). They differ only in the UI layer.

| Approach | Trade-offs |
|---|---|
| **Svelte + TypeScript** (picked) | Small and fast. Its HTML/CSS model is close to the mockup, so screens port almost one to one. Easy for teammates to change. |
| React + TypeScript | The largest ecosystem, and what Dropify uses. More boilerplate and a heavier bundle for the same screens. |
| Leptos (all Rust) | One language end to end. Smaller community, slower UI iteration, harder for teammates to contribute. |

Also dropped early: native Rust GUI toolkits (egui, iced, Slint). They cannot match the mockup's look without a lot of custom drawing, and their tray and top-bar support is weaker than Tauri's.

The owner picked **Tauri 2 + Svelte + TypeScript**.

## 5. Decisions made by the owner

- Name: **Tallyhour** (alternatives were offered and declined).
- Desktop app built with Tauri 2, Rust core, Svelte + TypeScript UI.
- Ubuntu and macOS.
- SQLite file storage.
- Running timer shown in the GNOME top bar and the macOS menu bar, with a tray menu. No global hotkey.
- Currencies: USD, EUR, IRT (Toman).
- Pay can be set as a monthly salary (the app works out the hourly rate) or an hourly rate.
- Required hours per month: a default in Settings (for example 145), plus a per-month override for months that differ (holidays, leave, a short first month).
- Pay settings are a single current set of values. Reports and exports always use today's settings, including for past months: after a raise, re-exporting an old month shows the new salary. Only required hours can differ per month (the override).
- The salary follows the Reports filters. Filtering to one project, one tag or billable-only recalculates worked hours, extra or missing hours and the salary from the filtered entries, against the period's full required hours (as in the mockup).
- For periods longer than a month, hours are settled over the whole period at once: worked and required hours are summed across the period first, so missing hours in one month are cancelled by extra hours in another.
- The export shows required hours, worked hours, extra hours and the salary.
- All report types (Summary, Detailed, Weekly), switchable.
- All export formats (PDF, Excel, CSV, JSON).
- Optional Clockify import, so anyone can bring their data.
- Rounding: left to me (see 7.4).
- No Persian for now.
- Dark and light themes. Indigo accent on cool slate. Green, amber and red are used only for status.
- Releases: GitHub Actions builds installers on every version tag and publishes them to GitHub Releases.
- Everything visible in the mockup, after the changes listed in the non-goals.

## 6. Architecture

```
tallyhour/
  Cargo.toml                  workspace
  rust-toolchain.toml
  crates/
    tallyhour-core/           pure domain logic, no Tauri, no SQL
    tallyhour-store/          SQLite persistence (rusqlite), migrations
    tallyhour-export/         PDF, XLSX, CSV, JSON writers
  src-tauri/                  the Tauri app: commands, tray, idle, notifications
  ui/                         Svelte + TypeScript front end (Vite)
  docs/
```

### 6.1 `tallyhour-core`

Pure functions and types, fully unit-tested. No I/O.

- Domain types: `Project`, `Tag`, `TimeEntry`, `Settings`, `PayMode`, `Currency`, `Rounding`, `MonthOverride`, `Period`.
- `required`: required minutes for any period (7.2).
- `pay`: salary calculation (7.3).
- `rounding`: per-entry rounding (7.4).
- `report`: filtering, grouping, Summary, Detailed and Weekly builders, chart series (section 8).
- `period`: presets (this week, last week, this month, last month, …), shifting a period back and forward.
- `money`: formatting and integer minor-unit arithmetic per currency.
- `clockify`: parsing the Clockify detailed CSV into import rows (section 10).

### 6.2 `tallyhour-store`

- Opens the database file, runs migrations on start-up, and uses WAL mode.
- One repository per aggregate: projects, tags, entries, settings, month overrides.
- All writes are transactional.
- The running timer is a row with no end time, so it survives restarts (6.5).

### 6.3 `tallyhour-export`

- Takes a `core` report plus the statement options and writes bytes. It never touches the database.
- One writer per format (section 9).

### 6.4 `src-tauri`

- Thin Tauri commands that call store and core and return serialisable view models. Types are exported to TypeScript with `ts-rs`.
- Tray icon and menu (section 12).
- Idle detection, the start reminder and the long-timer warning (section 13).
- Single-instance plugin: opening the app again focuses the existing window.
- Window-state plugin: remembers the window size and position.
- Closing the window hides it to the tray. The app quits only from the tray's Quit item or Cmd/Ctrl+Q.

### 6.5 Running timer

- At most one entry has `end_utc = NULL`. Starting a new timer stops the current one first.
- The UI and tray tick from the start time. Nothing is saved every second.
- The timer survives window close, app restart and reboot, because the open row is in the database.
- On start-up, if an open entry is older than the long-timer threshold, show the long-timer prompt (section 13).

### 6.6 UI (`ui/`)

- Svelte + TypeScript, built with Vite.
- Folders: `routes/`-style screen components, `components/` (shared controls), `stores/`, `services/` (Tauri calls), `types/` (generated and hand-written), `constants/`, `styles/`.
- Screens: Time tracker, Calendar, Reports, Projects (Projects and Tags tabs), Settings.
- Dialogs: Export, Add/Edit entry, Project, Idle prompt. Toasts for confirmations and undo.
- Shared controls, built once and reused:
  - `Picker`: list picker with color dots, a ✓ on the selected option, optional search, and per-option meta such as hours.
  - `DatePicker`: single date, Monday first, with Today and Yesterday.
  - `RangePicker`: period presets plus a two-month calendar.
  - `TimeField`: 24-hour; accepts `930`, `9:30`, `1745`.
  - `Checkbox`, `Switch`, `Segmented`, `Button`, `IconButton`, `Card`, `Kpi`, `ProgressBar`, `Dialog`, `Toast`.
- Theme: CSS variables, as in the mockup. Dark is the default; it follows the system theme until the user picks one.

## 7. Data and rules

### 7.1 Data model (SQLite)

```
projects(id, name UNIQUE, color, billable_default, estimate_minutes NULL, archived, created_at)
tags(id, name UNIQUE)
entries(id, description, project_id NULL -> projects, billable, start_utc, end_utc NULL, created_at, updated_at)
entry_tags(entry_id, tag_id)
settings(key PRIMARY KEY, value)          -- typed access through core::Settings
month_overrides(year_month PRIMARY KEY, required_minutes)
schema_version
```

- Times are stored in UTC (milliseconds). Days, weeks and months are worked out in the time zone chosen in Settings (default: the machine's).
- An entry belongs to the local date it starts on, even when it crosses midnight. This matches the mockup, where an end time earlier than the start means the next day.
- A project that has entries cannot be deleted, only archived (as in the mockup).
- Deleting a tag removes it from its entries.

### 7.2 Required hours

- `settings.required_hours_default` (for example 145).
- `month_overrides` can replace it for a given `YYYY-MM`.
- A month's required minutes are spread evenly over its Monday-to-Friday days.
- The required minutes for any period = the sum, over each weekday in the period, of that month's required minutes ÷ the number of weekdays in that month.
- A full month therefore gives exactly that month's required hours.

### 7.3 Pay

Pay always uses the current settings (section 5). Pay is calculated once over the whole period, never month by month.

Definitions:
- `W` = worked minutes in the period, after rounding and after the Reports filters.
- `R` = required minutes in the period (7.2), never filtered.
- `m` = overtime multiplier (1, 1.25, 1.5, 2, or 0 for unpaid).

- **Monthly salary.**
  - period salary `S` = for each month the period touches, salary × (weekdays of that month inside the period ÷ weekdays in that month), added up. A full month gives exactly one salary.
  - effective hourly rate = `S` ÷ `R` in hours. For one full month this is salary ÷ that month's required hours (the override, if set, otherwise the default).
  - regular pay = rate × min(W, R) if "deduct missing hours" is on, otherwise `S`
  - overtime pay = max(0, W − R) × rate × m
- **Hourly rate.**
  - regular pay = rate × min(W, R)
  - overtime pay = max(0, W − R) × rate × m
- Salary = regular pay + overtime pay.
- Money is calculated in integer minor units (cents for USD and EUR, whole Toman for IRT) with one final rounding, half away from zero. It is never summed as floating point.
- The statement always shows the working: worked, required, difference, effective hourly rate, regular pay, overtime hours × multiplier, and total. It also shows the pay settings used and, when filters are active, which filters were applied, so a number can always be explained from what is printed next to it.
- The group table's "Value" column = the group's hours × the effective hourly rate (no overtime multiplier), as in the mockup.
- **One amount, any currency (my call).** Settings hold one salary or rate and one currency. Switching the currency changes only the label and decimals; the app never converts amounts.

### 7.4 Rounding (my call)

- Settings offer: Off (default), 5, 15 or 30 minutes.
- Each entry is rounded to the nearest step before summing.
- Rounding applies only to reports and exports. Stored entries are never changed.

### 7.5 Settings

- Pay: mode, currency, amount, default required hours, overtime multiplier, deduct missing hours, rounding.
- Report header: your name, manager's name.
- Tracking switches:
  - ask about idle time after N minutes away (default 10),
  - remind me to start at HH:MM on workdays (default 09:30),
  - warn when a timer runs over N hours (default 10),
  - show the running timer in the top bar.
- Data: database path (read only), Clockify import, JSON backup, JSON restore.
- Theme.

### 7.6 Per-month override UI (new; not in the mockup)

- **Settings → Pay** gets a "Months with different hours" list with Month, Required hours and Remove, plus "Add month". It uses the app's own pickers and fields.
- **Reports**, when the period is a single month, shows on the Required tile either "145h · default" or "120h · set for this month", with an "Edit" link that opens the same override inline.

## 8. Reports

Everything below follows the mockup.

- Tabs: Summary, Detailed, Weekly.
- Period: a range picker with presets (Today, Yesterday, This week, Last week, This month, Last month, This year, Last year, Custom), a two-month calendar, and ‹ › to shift the period. The default is last month.
- Filters: project, tag and billable, using custom pickers that show each option's hours in the period. An active filter is highlighted. "Clear filters" resets them.
- Group by: project, tag, day or description.
- KPI tiles:
  - Worked (with a progress bar against required, green when reached),
  - Required,
  - Extra hours (amber) or missing hours (red),
  - Salary for the period (green).
  - Durations read as "150h 45m", not "150:45".
- Summary tab:
  - hours-per-day bar chart (monthly buckets for long periods) with a dashed target line,
  - a split list by group,
  - a group table with columns: name, entry count, hours, share, value.
- Detailed tab: one row per entry, with "show more" paging.
- Weekly tab: groups × weeks matrix with totals.
- Tables and exports keep `H:MM`.

## 9. Exports

The Export dialog has:

- Format: PDF, Excel, CSV or JSON.
- Report: Salary statement, Summary, Detailed or Weekly.
- Options: include the salary, the project table, the entry list, and signature lines.
- A live preview.

It uses the current Reports period and filters.

The file is saved through the system save dialog. The default name is `tallyhour-<report>-<YYYY-MM-DD>_<YYYY-MM-DD>.<ext>`.

| Format | How |
|---|---|
| PDF | A4, generated in Rust from the report model, with an embedded font. Layout as in the mockup's preview: header (name, manager, period), hours summary, salary working, project table, entries, signature lines. Builder's choice of pure-Rust PDF library; it must embed fonts and lay out tables, and must not need a browser. |
| Excel | A real `.xlsx` via `rust_xlsxwriter`. One sheet per section (Summary, Projects, Entries). Numbers stay numeric, with hours in both `H:MM` and decimal. |
| CSV | `csv` crate, UTF-8. One file for the report type chosen. The header row matches the mockup (for example `Project,Entries,Hours,Decimal hours,Share`). |
| JSON | `serde_json`, pretty-printed, versioned (`"schema": 1`). Contains the period, the settings snapshot, the totals, the pay breakdown, the groups and the entries. |

## 10. Import, backup and restore

- **Clockify CSV import** ("Detailed report" export).
  - Columns used: Project, Description, Tags, Billable, Start Date, Start Time, End Date, End Time.
  - Date and time formats depend on each Clockify user's settings (MM/DD/YYYY vs DD/MM/YYYY, 12h vs 24h). The importer detects the format from the file's values (my call). When the file is ambiguous (for example every day is 12 or less), the import preview asks the user to pick the date order before anything is written.
  - An import preview shows the detected format, the row count, new projects and tags, and skipped rows, then the user confirms.
  - Client and other columns are ignored.
  - Missing projects and tags are created.
  - Exact duplicates (same start, end and description) are skipped.
  - A summary toast reports what was imported.
- **Backup**: the whole database as versioned JSON, through the save dialog.
- **Restore** (my call; a backup is not much use without it): pick a backup file, see a summary of what it contains, then confirm. Restore replaces all data. A safety copy of the current database file is written next to it first.
- The mockup's "Reset demo data" button exists only in the mockup. The real app ships with no demo data.

## 11. Testing and quality

- `tallyhour-core`: unit tests for required hours (including overrides and partial months), pay in both modes and with every multiplier and the deduct toggle, rounding, the period presets, report grouping and the weekly matrix, and the Clockify parser. Cases are taken from the mockup's numbers. For example, November 2026 at $2,600 a month with 145 required hours, and 150:45 worked, gives $2,703.10.
- `tallyhour-store`: tests against an in-memory SQLite database (migrations, repositories, the single running timer).
- `tallyhour-export`: tests checking the structure of each format, such as CSV headers, JSON schema, XLSX sheet names, and that the PDF is produced.
- UI: Vitest tests for the shared controls and key screen logic.
- Tests run one file at a time, with parallelism off (`--test-threads=1`, Vitest `--no-file-parallelism`). There are no whole-suite runs on the owner's machine; CI runs the suites.
- Lint: `cargo clippy -D warnings`, `cargo fmt --check`, ESLint, Prettier, and `svelte-check`.

## 12. Tray and top bar

As in the mockup's tray artboard: minimal.

- **Top bar or menu bar title**: "● 1:24:05" while tracking; the icon only when idle. It can be turned off in Settings.
- **Menu while tracking**: description, project and elapsed time (not clickable); Stop timer; Open Tallyhour; Quit.
- **Menu while idle**: Start timer (continues the last entry's description and project); Open Tallyhour; Quit.
- **Linux**: uses the AppIndicator/StatusNotifier tray, which Ubuntu's GNOME enables by default. The label beside the icon shows the time.
  - If the label is not supported on a given setup, the tooltip and menu header still show the time.
- **macOS**: uses the menu-bar status item, with its title set to the time.

## 13. Tracking helpers

- **Idle detection.**
  - When the computer has been idle longer than N minutes while a timer runs, then on return show the idle prompt from the mockup: keep the time, remove the idle time and keep going, or remove the idle time and stop.
  - Linux GNOME uses Mutter's `IdleMonitor` over D-Bus; macOS uses the system idle time.
- **Start reminder.** A system notification at HH:MM on Monday to Friday if no timer is running.
- **Long-timer warning.** A notification when a timer passes N hours, and on start-up if an open entry is already over N hours.

## 14. Releases

- Version tags `vX.Y.Z` trigger GitHub Actions, which build and publish:
  - Ubuntu: `.deb` and `.AppImage` (x86_64).
  - macOS: `.dmg` for Apple Silicon and Intel. These are unsigned; the README explains how to open an unsigned app.
- Pushes and pull requests run lint and tests in CI.
- The README covers what it does, screenshots, install, build from source, and where the data lives.

## 15. Milestones (order of work)

1. Workspace skeleton, toolchain, CI lint and test, the design system (theme tokens and shared controls).
2. Core and store: data model, migrations, projects, tags, entries, and the running timer.
3. Time tracker screen (timer, manual mode, recent entries, edit dialog).
4. Projects and Tags screen.
5. Settings: pay, report header and month overrides.
6. Reports: the period picker, all three tabs, filters, grouping and KPIs.
7. Exports: PDF, XLSX, CSV and JSON, plus the export dialog.
8. Calendar screen.
9. Tray and top bar.
10. Idle detection, reminders and the long-timer warning.
11. Clockify import, backup and restore.
12. Release pipeline and README.

## 16. Left to the builder

- The PDF library, within the constraints in section 9.
- The idle-time crate or direct D-Bus/IOKit calls.
- The exact SQL schema details (indexes, column types) and the migration tool, if any beyond hand-written SQL files.
- Svelte state management (plain Svelte stores are preferred).
- Exact pinned versions, chosen at scaffold time as the latest stable releases.
- Icons: an inline SVG icon set in the mockup's style, or a small icon library.

## 17. My calls (for the owner to check)

- Rounding defaults to Off, rounds each entry to the nearest step, and applies only to reports and exports.
- Money is calculated in integer minor units, with half-away-from-zero rounding.
- An entry belongs to the local date it starts on.
- Closing the window keeps the app in the tray. Quit is in the tray menu.
- JSON restore is added next to backup, with a safety copy taken first.
- The theme follows the system until the user chooses one.
- A multi-crate workspace keeps the pay and report logic testable without Tauri.
- For periods that cover months with different required hours, the monthly salary is spread by weekdays and divided by the period's total required hours, giving one effective hourly rate for the period.
- One salary or rate amount; switching currency only relabels it, with no conversion.
- The Clockify importer detects the date and time format and asks only when the file is ambiguous.
- The start reminder also fires late, up to 120 minutes after the set time. So if the laptop wakes at 09:45, or the app starts at 11:29, you still get the 09:30 reminder. It fires at most once a day, on weekdays only, and not at all if a timer was already running.
- If the app restarts inside that 120-minute window and no timer is running, the start reminder can fire a second time that day. The app does not remember across restarts that it already reminded you.
- "Remove the idle time and keep going" moves the running entry's start later by the time you were away. It stays one entry; no second entry is made. It never moves the start past the time you came back.
- Two idle edge cases are accepted. If the idle source stops answering for a few seconds, the away time can end up to about 6 seconds late, which rounds away. If the app cannot read its database for 10 minutes or more, that gap looks like sleep, so you are asked about it.
- The macOS builds use ad-hoc signing (`signingIdentity "-"` in `tauri.conf.json`). This departs from section 14, which says "unsigned": the app is still not signed by an Apple Developer ID, which is how the README reads "unsigned", but Apple Silicon needs some signature to run it. Without it, macOS reports the app as "damaged".
