use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::report::{WeeklyMatrix, WeeklyRow};

use super::GroupColors;
use crate::types::{WeeklyCellView, WeeklyRowView, WeeklyView};

/// Formats the weekly matrix; every cell is `H:MM`.
pub struct WeeklyMapper;

impl WeeklyMapper {
    pub fn view(matrix: &WeeklyMatrix) -> WeeklyView {
        WeeklyView {
            columns: matrix.columns.iter().map(|c| c.label.clone()).collect(),
            rows: matrix
                .rows
                .iter()
                .enumerate()
                .map(|(index, row)| Self::row(row, index))
                .collect(),
            totals: matrix
                .totals
                .iter()
                .map(|m| DurationFormat::hm(*m))
                .collect(),
            total: DurationFormat::hm(matrix.total),
        }
    }

    fn row(row: &WeeklyRow, index: usize) -> WeeklyRowView {
        WeeklyRowView {
            key: row.group.key.clone(),
            name: row.group.name.clone(),
            color: GroupColors::of(&row.group, index),
            cells: row.cells.iter().map(|m| Self::cell(*m)).collect(),
            total: DurationFormat::hm(row.group.minutes),
        }
    }

    fn cell(minutes: i64) -> WeeklyCellView {
        WeeklyCellView {
            text: DurationFormat::hm(minutes),
            empty: minutes == 0,
        }
    }
}
