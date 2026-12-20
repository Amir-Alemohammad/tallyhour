# Weekly report chart: design

Date: 2026-12-20. Status: approved 2026-12-20 (user: "replace the table and show the weekly chart").

## Why

In the Weekly report PDF, the hours per week are a plain table ("Nov 11–15 27:10", …). The user
wants to see the weeks at a glance, so the PDF shows them as a chart instead.

## Decided

- In the Weekly report's PDF and its Export dialog preview, the week table is **replaced** by a
  vertical bar chart. One bar per week, in period order.
- Each bar's height is proportional to that week's hours; the tallest week fills the chart height.
- The hours (`27:10`) are printed above each bar; the week label (`Nov 11–15`) under it.
- Under the chart, a total line: `Total` on the left and the period total (`203:53`) on the
  right, bold, like the tables' total rows.
- Bars use one soft indigo (`#7D93E8`), no shadows, no gradient; labels in the page's small muted
  style; one faint base line (`#EEF0F2`) under the bars. Calm style, matching the statement.
- Excel, CSV and JSON keep the week data as tables. Only the PDF and its preview change.

## My calls (the user may overrule)

- **No expected-hours line.** It was offered and not asked for; required hours are monthly, so a
  weekly target would be an estimate.
- **More than 13 weeks** (a long custom period): the bars and labels would be too narrow to read,
  so the PDF and preview fall back to today's week table.
- A week with no hours gets no bar and shows `0:00`.
- The chart is never split across pages: if it does not fit, it starts on the next page.

## Non-goals

- No other chart (projects, days), no legend, no colours per project.
- No change to the Weekly report's numbers or to the other report kinds.

## Constraints

- Clean code rules (constants in `constants/`, types in `types/`, one responsibility per file,
  helpers as classes or private methods, no free helper functions in tests).
- The PDF can only draw text and lines today; filled rectangles are added to the page model and
  the renderer for the bars.
- Tests one file at a time.
