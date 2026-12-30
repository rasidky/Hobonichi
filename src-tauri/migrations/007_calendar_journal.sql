-- Phase 7A: calendar events, journal on disk metadata, templates

CREATE TABLE IF NOT EXISTS calendar_categories (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '#819477',
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS calendar_events (
  id TEXT PRIMARY KEY NOT NULL,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  category_id TEXT REFERENCES calendar_categories(id),
  project_id TEXT REFERENCES projects(id),
  location TEXT NOT NULL DEFAULT '',
  all_day INTEGER NOT NULL DEFAULT 0,
  -- ISO8601 with offset for timed events; date-only YYYY-MM-DD for all-day start/end
  start_at TEXT NOT NULL,
  end_at TEXT NOT NULL,
  timezone TEXT NOT NULL DEFAULT '',
  recurrence_rule TEXT,
  recurrence_parent_id TEXT REFERENCES calendar_events(id) ON DELETE CASCADE,
  is_exception INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_calendar_events_range ON calendar_events(start_at, end_at);
CREATE INDEX IF NOT EXISTS idx_calendar_events_deleted ON calendar_events(deleted_at);
CREATE INDEX IF NOT EXISTS idx_calendar_events_category ON calendar_events(category_id);
CREATE INDEX IF NOT EXISTS idx_calendar_events_project ON calendar_events(project_id);

CREATE TABLE IF NOT EXISTS calendar_event_reminders (
  id TEXT PRIMARY KEY NOT NULL,
  event_id TEXT NOT NULL REFERENCES calendar_events(id) ON DELETE CASCADE,
  minutes_before INTEGER NOT NULL DEFAULT 15,
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_calendar_reminders_event ON calendar_event_reminders(event_id);

-- Extend journal (002 had body in-row; 7A moves content to journal/*.md)
ALTER TABLE journal_entries ADD COLUMN title TEXT NOT NULL DEFAULT '';
ALTER TABLE journal_entries ADD COLUMN file_path TEXT;
ALTER TABLE journal_entries ADD COLUMN content_hash TEXT NOT NULL DEFAULT '';
ALTER TABLE journal_entries ADD COLUMN excerpt TEXT NOT NULL DEFAULT '';
ALTER TABLE journal_entries ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE journal_entries ADD COLUMN created_at TEXT;
ALTER TABLE journal_entries ADD COLUMN deleted_at TEXT;

CREATE TABLE IF NOT EXISTS journal_templates (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  body_template TEXT NOT NULL,
  is_system INTEGER NOT NULL DEFAULT 0,
  is_default_daily INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS journal_links (
  journal_id TEXT NOT NULL REFERENCES journal_entries(id) ON DELETE CASCADE,
  entity_type TEXT NOT NULL,
  entity_id TEXT NOT NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (journal_id, entity_type, entity_id)
);

CREATE VIRTUAL TABLE IF NOT EXISTS journal_entries_fts USING fts5(
  entry_id UNINDEXED,
  title,
  excerpt,
  tokenize = 'unicode61'
);