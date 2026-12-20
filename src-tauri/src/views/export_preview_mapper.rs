use tallyhour_export::cell_text::CellText;
use tallyhour_export::constants::{
    FILTERS_PREFIX, MANAGER_PREFIX, SIGNATURE_EMPLOYEE, SIGNATURE_MANAGER,
};
use tallyhour_export::types::{
    Align, CellTone, ExportDocument, Row, RowStyle, Section, SectionKind,
};

use crate::constants::{PREVIEW_ENTRY_ROWS, PREVIEW_MORE_PREFIX, PREVIEW_MORE_SUFFIX};
use crate::types::{PagePreview, PreviewColumn, PreviewRow, PreviewTable};
use crate::views::PreviewChartMapper;

/// Lays out the first page of the PDF for the dialog. It only formats: every cell is the text
/// the PDF prints.
pub struct ExportPreviewMapper;

impl ExportPreviewMapper {
    pub fn page(doc: &ExportDocument) -> PagePreview {
        PagePreview {
            title: doc.title.clone(),
            period_label: doc.period_label.clone(),
            employee: doc.employee.clone(),
            manager_line: Self::manager_line(&doc.manager),
            filters: doc
                .filters
                .as_ref()
                .map(|filters| format!("{FILTERS_PREFIX}{filters}")),
            tables: doc.printed_sections().map(Self::table).collect(),
            signature: Self::signature(doc.signature),
            footer: doc.footer.clone(),
        }
    }

    fn manager_line(manager: &str) -> String {
        if manager.is_empty() {
            String::new()
        } else {
            format!("{MANAGER_PREFIX}{manager}")
        }
    }

    fn signature(on: bool) -> Vec<String> {
        if on {
            vec![
                SIGNATURE_EMPLOYEE.to_string(),
                SIGNATURE_MANAGER.to_string(),
            ]
        } else {
            Vec::new()
        }
    }

    fn table(section: &Section) -> PreviewTable {
        let printed = section.printed();
        let (rows, hidden) = Self::visible_rows(section.kind, &printed.rows);
        PreviewTable {
            title: section.print_title.clone(),
            header: section.print_header,
            columns: printed
                .columns
                .iter()
                .map(|column| PreviewColumn {
                    header: column.header.clone(),
                    right: column.align == Align::Right,
                    width: column.print_width.unwrap_or_default(),
                })
                .collect(),
            rows: rows.iter().copied().map(Self::row).collect(),
            note: (hidden > 0)
                .then(|| format!("{PREVIEW_MORE_PREFIX}{hidden}{PREVIEW_MORE_SUFFIX}")),
            chart: section.print_chart.as_ref().map(PreviewChartMapper::chart),
        }
    }

    /// The rows to show and how many entries were cut: the entries table keeps its first
    /// `PREVIEW_ENTRY_ROWS` data rows and its total row.
    fn visible_rows(kind: SectionKind, rows: &[Row]) -> (Vec<&Row>, usize) {
        let data = rows
            .iter()
            .filter(|row| row.style != RowStyle::Total)
            .count();
        if kind != SectionKind::Entries || data <= PREVIEW_ENTRY_ROWS {
            return (rows.iter().collect(), 0);
        }
        let mut shown = 0;
        let kept = rows
            .iter()
            .filter(|row| {
                if row.style == RowStyle::Total {
                    return true;
                }
                shown += 1;
                shown <= PREVIEW_ENTRY_ROWS
            })
            .collect();
        (kept, data - PREVIEW_ENTRY_ROWS)
    }

    fn row(row: &Row) -> PreviewRow {
        PreviewRow {
            cells: row
                .cells
                .iter()
                .map(|cell| CellText::printed(row, cell))
                .collect(),
            strong: matches!(row.style, RowStyle::Strong | RowStyle::Total),
            due: row.style == RowStyle::Due,
            tones: row.cells.iter().map(CellTone::of).collect(),
        }
    }
}
