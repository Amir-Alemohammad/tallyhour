use std::cmp::Reverse;

use crate::types::ColumnSlot;

/// Places overlapping blocks of one day side by side.
pub struct ColumnLayout;

impl ColumnLayout {
    /// One slot per `(top, bottom)` extent, in input order. Touching blocks do
    /// not overlap; ties on top go to the taller block, then the earlier index.
    pub fn assign(extents: &[(i64, i64)]) -> Vec<ColumnSlot> {
        let mut slots = vec![
            ColumnSlot {
                column: 0,
                columns: 1
            };
            extents.len()
        ];
        let mut cluster: Vec<usize> = Vec::new();
        let mut column_bottoms: Vec<i64> = Vec::new();
        let mut cluster_bottom = i64::MIN;
        for index in Self::sorted_indices(extents) {
            let (top, bottom) = extents[index];
            if top >= cluster_bottom {
                Self::close(&mut slots, &cluster, column_bottoms.len());
                cluster.clear();
                column_bottoms.clear();
                cluster_bottom = i64::MIN;
            }
            let column = Self::place(&mut column_bottoms, top, bottom);
            slots[index].column = column as u32;
            cluster.push(index);
            cluster_bottom = cluster_bottom.max(bottom);
        }
        Self::close(&mut slots, &cluster, column_bottoms.len());
        slots
    }

    fn sorted_indices(extents: &[(i64, i64)]) -> Vec<usize> {
        let mut indices: Vec<usize> = (0..extents.len()).collect();
        indices.sort_by_key(|&i| (extents[i].0, Reverse(extents[i].1 - extents[i].0), i));
        indices
    }

    /// First-fit: the first column free at `top`, else a new one.
    fn place(column_bottoms: &mut Vec<i64>, top: i64, bottom: i64) -> usize {
        match column_bottoms.iter().position(|&end| end <= top) {
            Some(column) => {
                column_bottoms[column] = bottom;
                column
            }
            None => {
                column_bottoms.push(bottom);
                column_bottoms.len() - 1
            }
        }
    }

    fn close(slots: &mut [ColumnSlot], cluster: &[usize], columns: usize) {
        for &index in cluster {
            slots[index].columns = columns as u32;
        }
    }
}
