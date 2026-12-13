/// Prefix that stops Excel from running a text cell as a formula.
pub const CSV_FORMULA_GUARD: char = '\'';
pub const CSV_FORMULA_TRIGGERS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];
pub const CSV_RECORD_TERMINATOR: u8 = b'\n';
/// Lets Excel read the file as UTF-8.
pub const CSV_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
pub const CSV_MISSING_SECTION: &str = "the report has no table for this kind";
