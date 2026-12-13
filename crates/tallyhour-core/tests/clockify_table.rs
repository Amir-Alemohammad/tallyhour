mod support;

use support::ClockifyFixture;
use tallyhour_core::clockify::ClockifyTable;
use tallyhour_core::types::clockify_error::ClockifyError;

#[test]
fn reads_clockify_rows_with_bom_quotes_and_line_breaks() {
    let table = ClockifyTable::read(ClockifyFixture::US).unwrap();
    assert_eq!(table.records.len(), 3);
    let first = &table.records[0];
    assert_eq!(
        (
            first.line,
            first.project.as_str(),
            first.description.as_str()
        ),
        (2, "Platform API", "Rate limiter, phase 1")
    );
    assert_eq!(
        (first.tags.as_str(), first.billable.as_str()),
        ("backend, api", "Yes")
    );
    assert_eq!(
        (first.start_date.as_str(), first.start_time.as_str()),
        ("11/03/2026", "09:30:00 AM")
    );
    assert_eq!(table.records[1].description, "Said \"hi\"\nto the team");
    assert_eq!((table.records[1].line, table.records[2].line), (3, 5));
}

#[test]
fn matches_headers_ignoring_case_and_spaces_and_defaults_optional_columns() {
    let table = ClockifyTable::read(ClockifyFixture::LOOSE_HEADERS).unwrap();
    let record = &table.records[0];
    assert_eq!(
        (
            record.project.as_str(),
            record.billable.as_str(),
            record.end_time.as_str()
        ),
        ("", "", "10:00")
    );
}

#[test]
fn refuses_files_that_are_not_clockify_reports() {
    assert_eq!(
        ClockifyTable::read(ClockifyFixture::MISSING_COLUMN)
            .unwrap_err()
            .to_string(),
        "Not a Clockify Detailed report CSV (missing column End Time)"
    );
    assert_eq!(
        ClockifyTable::read(ClockifyFixture::HEADER_ONLY),
        Err(ClockifyError::NoRows)
    );
    assert_eq!(
        ClockifyTable::read(ClockifyFixture::EMPTY),
        Err(ClockifyError::NoRows)
    );
    assert_eq!(
        ClockifyTable::read(ClockifyFixture::NOT_UTF8),
        Err(ClockifyError::NotUtf8)
    );
}

#[test]
fn reads_the_other_fixture_files() {
    for (bytes, rows) in [
        (ClockifyFixture::DMY, 2),
        (ClockifyFixture::ISO, 1),
        (ClockifyFixture::AMBIGUOUS, 2),
        (ClockifyFixture::MIXED, 2),
    ] {
        assert_eq!(ClockifyTable::read(bytes).unwrap().records.len(), rows);
    }
}

#[test]
fn counts_lines_in_an_lf_file_with_a_quoted_break_and_a_blank_line() {
    let table = ClockifyTable::read(ClockifyFixture::LF_QUOTED_BLANK).unwrap();
    let lines: Vec<u64> = table.records.iter().map(|record| record.line).collect();
    assert_eq!(lines, vec![2, 3, 6]);
    assert_eq!(table.records[1].description, "Line one\nline two");
}

#[test]
fn counts_lines_in_a_crlf_file_with_a_quoted_break_and_a_blank_line() {
    let table = ClockifyTable::read(ClockifyFixture::CRLF_QUOTED_BLANK).unwrap();
    let lines: Vec<u64> = table.records.iter().map(|record| record.line).collect();
    assert_eq!(lines, vec![2, 3, 6]);
    assert_eq!(table.records[1].description, "Line one\r\nline two");
}
