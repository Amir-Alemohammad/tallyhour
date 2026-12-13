/// The column a block takes inside its cluster of overlapping blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnSlot {
    /// Zero-based column of the block.
    pub column: u32,
    /// Column count of the whole cluster the block belongs to.
    pub columns: u32,
}
