use serde::{Deserialize, Serialize};

/// The identifying fields every backup starts with; parsed alone before the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupHeader {
    pub app: String,
    pub kind: String,
    pub schema: u32,
    pub db_version: i64,
}

/// Every row of every table, enough to restore the database exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupDocument {
    pub app: String,
    pub kind: String,
    pub schema: u32,
    pub db_version: i64,
    pub created_at_utc_ms: i64,
    pub projects: Vec<BackupProject>,
    pub tags: Vec<BackupTag>,
    pub entries: Vec<BackupEntry>,
    pub settings: Vec<BackupSetting>,
    pub month_overrides: Vec<BackupMonthOverride>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupProject {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub billable_default: bool,
    pub estimate_minutes: Option<i64>,
    pub archived: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupTag {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupEntry {
    pub id: i64,
    pub description: String,
    pub project_id: Option<i64>,
    pub billable: bool,
    pub start_utc: i64,
    pub end_utc: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub tag_ids: Vec<i64>,
}

/// A raw `settings` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupSetting {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupMonthOverride {
    pub year_month: String,
    pub required_hours: u32,
}
