CREATE TABLE schema_version (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);
CREATE TABLE projects (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE, color TEXT NOT NULL,
  billable_default INTEGER NOT NULL DEFAULT 1, estimate_minutes INTEGER, archived INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
CREATE TABLE tags (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE entries (id INTEGER PRIMARY KEY, description TEXT NOT NULL DEFAULT '', project_id INTEGER REFERENCES projects(id) ON DELETE RESTRICT,
  billable INTEGER NOT NULL, start_utc INTEGER NOT NULL, end_utc INTEGER, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
  CHECK (end_utc IS NULL OR end_utc >= start_utc));
CREATE UNIQUE INDEX one_running_entry ON entries((1)) WHERE end_utc IS NULL;
CREATE INDEX entries_start ON entries(start_utc);
CREATE TABLE entry_tags (entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE, PRIMARY KEY (entry_id, tag_id));
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE month_overrides (year_month TEXT PRIMARY KEY, required_hours INTEGER NOT NULL CHECK (required_hours BETWEEN 0 AND 744));
