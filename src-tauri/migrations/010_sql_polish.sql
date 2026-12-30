-- Hobonichi migration 010: SQL polish (Phase 5B)

ALTER TABLE sql_script_versions ADD COLUMN title TEXT NOT NULL DEFAULT '';
ALTER TABLE sql_script_versions ADD COLUMN description TEXT NOT NULL DEFAULT '';
ALTER TABLE sql_script_versions ADD COLUMN dialect TEXT NOT NULL DEFAULT 'generic';
ALTER TABLE sql_script_versions ADD COLUMN db_version TEXT;
ALTER TABLE sql_script_versions ADD COLUMN content_hash TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_sql_script_versions_script ON sql_script_versions(script_id, created_at DESC);

CREATE TABLE IF NOT EXISTS sql_templates (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  body_template TEXT NOT NULL,
  dialect TEXT NOT NULL DEFAULT 'generic',
  db_version TEXT,
  is_system INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS sql_archive_daily_reports (
  id TEXT PRIMARY KEY NOT NULL,
  archive_date TEXT NOT NULL,
  script_count INTEGER NOT NULL,
  created_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_sql_archive_daily_date ON sql_archive_daily_reports(archive_date);

CREATE TABLE IF NOT EXISTS sql_script_notes (
  script_id TEXT NOT NULL REFERENCES sql_scripts(id) ON DELETE CASCADE,
  note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  PRIMARY KEY (script_id, note_id)
);

CREATE INDEX IF NOT EXISTS idx_sql_script_notes_note ON sql_script_notes(note_id);

CREATE TABLE IF NOT EXISTS sql_script_tasks (
  script_id TEXT NOT NULL REFERENCES sql_scripts(id) ON DELETE CASCADE,
  task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  PRIMARY KEY (script_id, task_id)
);

CREATE INDEX IF NOT EXISTS idx_sql_script_tasks_task ON sql_script_tasks(task_id);