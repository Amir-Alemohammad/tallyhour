use tallyhour_lib::types::EntryView;

/// Fixed running-entry data for the tray tests.
pub struct TrayFixture;

impl TrayFixture {
    pub const START: i64 = 1_765_600_000_000;
    /// 1:24:05 after `START`.
    pub const NOW: i64 = Self::START + 5_045_000;

    /// A running entry view: no end, no `to`, no minutes.
    pub fn running_view(
        id: i64,
        description: &str,
        project_name: &str,
        start_utc_ms: i64,
    ) -> EntryView {
        EntryView {
            id,
            description: description.to_string(),
            project_id: Some(1),
            project_name: project_name.to_string(),
            project_color: "#4C8DFF".to_string(),
            tag_ids: vec![],
            tag_names: vec![],
            billable: true,
            start_utc_ms,
            end_utc_ms: None,
            date: String::new(),
            from: String::new(),
            to: None,
            minutes: None,
            range_label: String::new(),
            duration_label: String::new(),
        }
    }

    pub fn spec() -> EntryView {
        Self::running_view(
            7,
            "Export spec for salary report",
            "Platform API",
            Self::START,
        )
    }
}
