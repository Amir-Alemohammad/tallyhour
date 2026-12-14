# Tallyhour: work time zone

Date: 2026-12-14. Status: draft for owner approval. It extends the main design in
`2026-12-13-tallyhour-design.md`.

## Why

Some people work in one country for an employer in another. For example, someone lives in
Spain and works for a company in Iran or Germany. The employer wants hours counted in the
employer's time zone: which day a session falls on, the week, the month, and therefore the
monthly hours and the pay. Today Tallyhour always uses the computer's time zone, so these
people cannot produce the report their employer expects.

## Decision (approach chosen by the owner)

One zone for everything. Settings gets a **Time zone** choice. Every part of the app uses
that zone: the tracker, the calendar, reports, exports, reminders, the idle prompt and the
top bar. The default is "System", so nothing changes for anyone who never touches the
setting.

Approaches that were considered:

- **A. One zone for everything (chosen).** Every screen shows the same numbers the manager
  sees, and a day is the same day everywhere. Cost: the clock times on screen are the
  employer's, not the user's own.
- **B. Employer zone for reports and exports only.** Rejected. The calendar and the report
  could put the same entry on different days, and the week totals would not match.
- **C. A zone stored on each entry.** Rejected as more than this need requires. Entries are
  already exact moments (UTC), so one display zone is enough.

## Behaviour

- **Setting.** `time_zone` is either `System` or an IANA zone name such as `Asia/Tehran` or
  `Europe/Berlin`. It is stored in the existing settings JSON, so no database migration is
  needed, and older saved settings load as `System`.
- **Picker.** A "Time zone" card in Settings with a searchable list. The first item is
  "System (Europe/Madrid)", showing the computer's actual zone name. Each item shows its
  current offset, for example "Asia/Tehran (UTC+03:30)". The list comes from the Rust side,
  so the UI never offers a zone the app cannot calculate.
- **Changing the zone.** The change applies immediately, with no restart. Before saving, the
  card says: "Existing entries will be shown in the new zone. Entries near midnight may move
  to another day, which can change monthly totals." Stored entries are never rewritten:
  they remain UTC moments.
- **Typing times.** Times typed into the tracker's manual mode or the calendar are clock
  times in the chosen zone.
- **Clockify import.** Clockify CSV clock times are read in the chosen zone. The import
  dialog shows which zone it is using.
- **Reminders.** The "start tracking" reminder time and its weekdays are read in the chosen
  zone.
- **Visible marker.** While the zone is not System, the tracker header shows a small "Times
  in Asia/Tehran" label, so the user is never confused about which clock they are seeing.
- **Exports.** PDF, Excel and CSV state the zone, for example "Times in Asia/Tehran
  (UTC+03:30)". JSON exports and backups include the setting; a restore brings it back.
- **Daylight saving.** Rules come from the tz database, so the Berlin and Madrid clock
  changes, and Iran's lack of them since 2022, are correct. Skipped and repeated hours are
  handled through the existing `LocalZone` rules: a repeated hour takes its earliest
  instant, and a skipped time is refused with the existing message.
- **Bad value.** If a stored name is unknown (for example, a hand-edited file), the app
  falls back to System. It does not crash, and Settings shows the fallback.

## Where it lands (builder notes)

- **Rust.** Add pinned `chrono-tz`. Add a `NamedZone` that implements the existing
  `LocalZone` trait, plus one place that builds the app's zone from the settings. Every
  `&SystemZone` passed in `src-tauri` commands and background loops uses that zone instead.
  Add a command that lists the zones with their current offsets.
- **UI.** Add one `ZoneClock` service that wraps `Intl.DateTimeFormat` with `timeZone` and
  gives today, the clock time and the date parts. Every use of a local `Date` getter that
  means "the user's day or time" switches to it: today, the week total, the clock labels,
  the date and month pickers' "Today" and the day watcher. Pure calendar arithmetic on
  dates the user picked stays as it is.
- **Main spec.** The line "Days, weeks and months are worked out in the machine's local time
  zone" becomes "…in the time zone chosen in Settings (default: the machine's)".

## Not in scope

- Week start day and work days, for an employer whose week starts on Saturday. This is a
  possible follow-up; it is not part of this change.
- Showing two clocks at once (yours and the employer's).
- Rewriting stored entries when the zone changes.

## Tests that matter

- Core: an entry at 23:30 Madrid time falls on the next day in `Asia/Tehran`, and the month
  boundaries in Tehran differ from Madrid's.
- Core: the Berlin spring-forward and fall-back hours behave as they do with `SystemZone`.
- An unknown zone name falls back to System.
- UI: `ZoneClock` returns the right day and time for a fixed instant in `Asia/Tehran` and
  `America/Los_Angeles`.
- Settings round trip: save the zone, reload it, back it up and restore it.
