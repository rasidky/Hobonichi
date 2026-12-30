-- Hobonichi migration 005: SQL scripts on disk + metadata

ALTER TABLE sql_scripts ADD COLUMN file_path TEXT;
ALTER TABLE sql_scripts ADD COLUMN description TEXT NOT NULL DEFAULT '';
ALTER TABLE sql_scripts ADD COLUMN db_version TEXT;
ALTER TABLE sql_scripts ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE sql_scripts ADD COLUMN deleted_at TEXT;
ALTER TABLE sql_scripts ADD COLUMN archived_at TEXT;
ALTER TABLE sql_scripts ADD COLUMN content_hash TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_sql_scripts_category ON sql_scripts(category_id);
CREATE INDEX IF NOT EXISTS idx_sql_scripts_dialect ON sql_scripts(dialect);
CREATE INDEX IF NOT EXISTS idx_sql_scripts_deleted ON sql_scripts(deleted_at);
CREATE INDEX IF NOT EXISTS idx_sql_scripts_updated ON sql_scripts(updated_at);
CREATE INDEX IF NOT EXISTS idx_sql_categories_parent ON sql_categories(parent_id);

CREATE VIRTUAL TABLE IF NOT EXISTS sql_scripts_fts USING fts5(
  script_id UNINDEXED,
  title,
  description,
  body,
  tokenize = 'porter unicode61'
);