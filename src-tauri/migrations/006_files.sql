-- Phase 6A: vault metadata extensions (bodies on disk under workspace/attachments or referenced paths)

ALTER TABLE files ADD COLUMN original_filename TEXT;
ALTER TABLE files ADD COLUMN file_extension TEXT;
ALTER TABLE files ADD COLUMN content_hash TEXT NOT NULL DEFAULT '';
ALTER TABLE files ADD COLUMN storage_mode TEXT NOT NULL DEFAULT 'managed';
ALTER TABLE files ADD COLUMN description TEXT NOT NULL DEFAULT '';
ALTER TABLE files ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE files ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0;
ALTER TABLE files ADD COLUMN deleted_at TEXT;
ALTER TABLE files ADD COLUMN imported_at TEXT;
ALTER TABLE files ADD COLUMN archive_date TEXT;
ALTER TABLE files ADD COLUMN reporting_date TEXT;
ALTER TABLE files ADD COLUMN ref_status TEXT;
ALTER TABLE files ADD COLUMN project_id TEXT REFERENCES projects(id);
ALTER TABLE files ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0;

UPDATE files SET original_filename = display_name WHERE original_filename IS NULL;
UPDATE files SET file_extension = '' WHERE file_extension IS NULL;

CREATE INDEX IF NOT EXISTS idx_files_category ON files(category_id);
CREATE INDEX IF NOT EXISTS idx_files_deleted ON files(deleted_at);
CREATE INDEX IF NOT EXISTS idx_files_hash ON files(content_hash);
CREATE INDEX IF NOT EXISTS idx_files_archive ON files(archive_date);
CREATE INDEX IF NOT EXISTS idx_files_imported ON files(imported_at);
CREATE INDEX IF NOT EXISTS idx_files_project ON files(project_id);
CREATE INDEX IF NOT EXISTS idx_files_storage ON files(storage_mode);

CREATE VIRTUAL TABLE IF NOT EXISTS files_fts USING fts5(
  file_id UNINDEXED,
  display_name,
  original_filename,
  description,
  tokenize='unicode61'
);

CREATE TABLE IF NOT EXISTS file_notes (
  file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
  PRIMARY KEY (file_id, note_id)
);

CREATE TABLE IF NOT EXISTS file_tasks (
  file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
  PRIMARY KEY (file_id, task_id)
);

CREATE TABLE IF NOT EXISTS file_sql_scripts (
  file_id TEXT NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  script_id TEXT NOT NULL REFERENCES sql_scripts(id) ON DELETE CASCADE,
  PRIMARY KEY (file_id, script_id)
);