/// Prefix that stops Excel from running a text cell as a formula.
pub const CSV_FORMULA_GUARD: char = '\'';
pub const CSV_FORMULA_TRIGGERS: [char; 4] = ['=', '+', '-', '@'];
pub const CSV_RECORD_TERMINATOR: u8 = b'\n';
pub const CSV_MISSING_SECTION: &str = "the report has no table for this kind";
