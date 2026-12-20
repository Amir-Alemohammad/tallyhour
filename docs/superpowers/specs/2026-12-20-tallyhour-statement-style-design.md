# Salary statement style: design

Date: 2026-12-20. Status: approved 2026-12-20.

## Why

The PDF salary statement goes to the user's manager. Today every block has the same weight:
seven salary rows in one table, with "Salary due" as just one bold row, then settings, projects
and signatures, all ruled the same way. The user finds it hard to read and wants it easy to read.

## What the user chose

- Mockup **A, "Calm and airy"**, from the browser comparison (A, B summary cards, C invoice style).
  No boxes and no colour bands: more space, small section labels, faint row lines, and a large
  "Salary due" at the end of the pay block.
- Approach **2**: regroup the statement in the shared document model and restyle it, rather than
  restyling the PDF only (approach 1, which would have kept one long salary table).

## Goals

- The PDF reads in this order: header, **Hours**, **Pay**, **Salary due**, **Pay settings used**,
  **Hours by project**, signatures, footer. This matches mockup A.
- "Salary due" is the first thing the eye finds.
- The Export dialog's page preview matches the PDF.
- The same calmer style applies to the Summary, Detailed and Weekly PDFs, because they share the
  layout code.

## Non-goals

- No change to any figure, label wording, rounding or pay rule.
- No logo, colour band, shaded box or new drawing primitive (filled shapes).
- The page keeps its fixed paper colours. (The softer dark app theme on this branch is a separate change the user asked for.)

## Content (shared model, `crates/tallyhour-export/src/document/`)

- The single `Statement` section becomes two sections, each with a print title:
  - **Hours**: Required hours, Worked hours, Extra (or Missing) hours.
  - **Pay**: Effective hourly rate, Salary for hours worked, Overtime pay, then **Salary due**.
- "Salary due" gets a new row style, `Due`, that only the Pay section uses. It replaces today's
  `Strong` there.
- Update 2026-12-20 (user): the PDF and its preview no longer print **Pay settings used**; the
  settings stay in the Excel, CSV and JSON exports.
- **Pay settings used** keeps its rows as they are: one row per setting. Mockup A merged three
  settings into one line to save space; separate rows stay clearer in Excel (my call).
- Excel summary sheet: the same rows in the same order, with a bold caption row before each group
  ("Hours", "Pay", "Pay settings used").
- CSV salary statement: the same rows in the same order, **without** caption rows. A CSV file is
  read by programs, so its shape stays flat (my call).
- JSON is unchanged.

## Style (PDF in `pdf/`, preview in `PagePreview.svelte`)

- Title 18 pt bold (was 16), with more space under the header block.
- Section titles: 8 pt, bold, uppercase, muted grey, with more space above them.
- Rows: 18 pt tall (was 15). Row lines are a fainter grey (`#EEF0F2`), with no line under the
  last row of a table.
- Salary due: a 1.5 pt dark line above it, the label in bold body text, and the amount in
  13 pt bold, right-aligned.
- Extra hours in amber (`#9A5A00`) and missing hours in red (`#C2373A`), matching the app's light
  theme. Every other figure stays in body text colour.
- Column headers ("Project", "Hours", "Share") use the same small uppercase muted style as the
  section titles.
- Signature lines and the footer are kept, with a little more space above the signatures.

## Constraints

- Follow the repo's clean-code rules: constants in `constants/`, types in `types/`, one
  responsibility per file, helpers in classes.
- The preview gets the row style and the cell ink from the Rust side through the generated
  `PreviewRow` type. Regenerate the TypeScript types with `pnpm types`.
- Run tests one file at a time, never the whole suite.
- Existing PDF layout, document, Excel, CSV and preview tests change with the design; new tests
  cover the Hours/Pay split, the `Due` row, the caption rows in Excel and their absence in CSV.

## Left to the builder

- Exact spacing values beyond those above, as long as a one-month statement still fits on one A4
  page with every option on.
- How the per-cell ink is carried: a field on the row or on the cell.
