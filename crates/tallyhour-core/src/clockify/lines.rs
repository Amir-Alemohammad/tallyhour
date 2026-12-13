/// Turns a record's byte offset into a 1-based line number.
///
/// `csv::Position` is one short after a CRLF line end (the record offset still points
/// at the `\n`), so lines are counted from the bytes themselves, quoted breaks included.
pub struct LineCounter<'a> {
    bytes: &'a [u8],
    offset: usize,
    line: u64,
}

impl<'a> LineCounter<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            offset: 0,
            line: 1,
        }
    }

    /// Offsets must not go backwards between calls.
    pub fn line_at(&mut self, byte: u64) -> u64 {
        let target = self.record_start(byte);
        if target > self.offset {
            let breaks = self.bytes[self.offset..target]
                .iter()
                .filter(|b| **b == b'\n')
                .count();
            self.line += breaks as u64;
            self.offset = target;
        }
        self.line
    }

    /// The offset of the record's first byte, past the `\n` of a CRLF the reader reports early.
    fn record_start(&self, byte: u64) -> usize {
        let at = usize::try_from(byte).map_or(self.bytes.len(), |b| b.min(self.bytes.len()));
        let after_cr = at > 0 && self.bytes.get(at - 1) == Some(&b'\r');
        if after_cr && self.bytes.get(at) == Some(&b'\n') {
            at + 1
        } else {
            at
        }
    }
}
