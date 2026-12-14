# Tallyhour

A desktop time tracker for people who get paid by the hour or by the month and report their hours to a manager. You clock in and out against projects during the month. At the end of the month, Tallyhour turns those hours into a salary statement. The statement shows the required hours, the hours worked, the extra or missing hours, and the salary.

It runs on **Ubuntu (GNOME)** and **macOS**. It keeps all data in a local SQLite file, has no account and no server, and makes no network calls.

![Tallyhour Reports screen in the dark theme](docs/images/preview-reports-dark.png)

<details>
<summary>Time tracker and Calendar screens</summary>

![Tallyhour Time tracker screen in the dark theme](docs/images/preview-tracker-dark.png)

![Tallyhour Calendar screen in the dark theme](docs/images/preview-calendar-dark.png)

</details>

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
- **Idle prompt and reminders.** When you come back after being away with a timer running, Tallyhour asks what to do with the idle time. A weekday reminder to start the timer, and a warning when a timer has run for too many hours.
- **Clockify import.** Bring in your existing data from a Clockify CSV export.
- **Work time zone.** Settings has a Time zone card with a searchable list of IANA zones. The first item is "System (your computer's zone)", and each zone shows its UTC offset. A zone applies at once. The tracker, calendar, reports, pay, exports, reminders, idle prompt, tray, typed times and the Clockify import all count and show time in that zone. Stored entries are never rewritten, so entries near midnight can move to another day. While the zone is not System, the tracker shows "Times in <zone>". PDF, Excel and CSV exports state the zone. Backups keep it, and a restore brings it back. This suits working in one country for an employer in another, when you must report hours in the employer's time zone.
- **Backup and restore (JSON).**
- **Dark and light themes.**

## Install

Download the package for your system from the [latest release](../../releases/latest).

### Ubuntu 24.04 and later

```bash
sudo apt install ./Tallyhour_<version>_amd64.deb
```

apt installs the tray library too.

Or use the AppImage:

```bash
chmod +x Tallyhour_<version>_amd64.AppImage
./Tallyhour_<version>_amd64.AppImage
```

### macOS 13 and later

Pick `aarch64` for Apple Silicon or `x64` for Intel. Open the `.dmg` and drag Tallyhour to Applications.

> Tallyhour is not signed by Apple, so macOS blocks it the first time. Open **System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway** next to the Tallyhour message, then confirm. On macOS 13 and 14 you can instead Control-click Tallyhour in Applications and choose **Open**. If macOS says the app "is damaged", run `xattr -dr com.apple.quarantine /Applications/Tallyhour.app` in Terminal and open it again.

### Uninstall

Run `sudo apt remove tallyhour`, or delete the AppImage or the app. Uninstalling leaves your data in place.

## The top bar on GNOME

> On Ubuntu the running timer appears in the top bar through the AppIndicator extension ("Ubuntu AppIndicators"), which Ubuntu turns on by default. On other GNOME desktops, install and enable the "AppIndicator and KStatusNotifierItem Support" extension. Without it there is no top-bar icon: closing the window still keeps the timer running, and opening Tallyhour again brings the window back.

## Getting started

1. Open **Settings → Pay** and set your salary or hourly rate, the currency, and the required hours.
2. Add your **Projects**.
3. Start the timer, or add time in the tracker or the calendar.
4. At the end of the month, open **Reports → This month**.
5. Click **Export → PDF**.

## How the salary is calculated

- **Monthly salary.** The hourly rate is the salary divided by the month's required hours.
  - Hours above the requirement are paid at the overtime rate.
  - If "deduct missing hours" is on, hours below the requirement are deducted.
- **Hourly rate.** You are paid for the hours you worked, up to the required hours. Hours above that are paid at the overtime rate.

Every amount is calculated with exact fractions and rounded once, so the statement never loses a cent to rounding.

## Your data and privacy

Tallyhour keeps everything in one SQLite file:

- Linux: `~/.local/share/tallyhour/tallyhour.db`
- macOS: `~/Library/Application Support/tallyhour/tallyhour.db`

**Settings → Data** has backup (JSON), restore (with a safety copy written next to the database first), and Clockify import.

> Tallyhour has no account, no server, no telemetry and no updater. It makes no network calls. Your hours and pay settings never leave your computer unless you export or back them up yourself.

## Building from source

Prerequisites:

- Rust through [rustup](https://rustup.rs). The version is pinned in `rust-toolchain.toml`.
- Node 23.6 or later.
- pnpm 11 (`corepack enable`).

On Ubuntu, install the system libraries:

```bash
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev build-essential
```

Then:

```bash
pnpm install
pnpm tauri dev
pnpm tauri build --bundles deb   # or --bundles dmg on macOS
```

Run tests one file at a time:

```bash
cargo test -p tallyhour-core --test pay -- --test-threads=1
npx vitest run --config ui/vite.config.ts <file> --no-file-parallelism
```

Lint with `pnpm lint` and `pnpm lint:rust`. Check the release configuration with `pnpm check:bundle` and `pnpm check:version`.

## Project layout

Tallyhour is a [Tauri 2](https://tauri.app) app: a Rust core with SQLite (through `rusqlite`), and a Svelte and TypeScript interface.

```
crates/
  tallyhour-core/    pure domain logic: required hours, pay, periods, reports
  tallyhour-store/   SQLite persistence, backup and restore
  tallyhour-export/  PDF, Excel, CSV and JSON exports
src-tauri/           the app shell, commands and tray
ui/                  the Svelte interface
scripts/             release checks
docs/                design document, plans and images
```

## Credits

- PDF exports embed Noto Sans.
- The interface uses Inter, JetBrains Mono and Space Grotesk.
- All four are under the SIL Open Font License 1.1. Their license texts ship in every package under `licenses/`, and the source copies are in `crates/tallyhour-export/assets/fonts/OFL.txt` and the `@fontsource` packages.
- The file names under `licenses/` come from `bundle.resources` in `src-tauri/tauri.conf.json`.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

[MIT](LICENSE)
