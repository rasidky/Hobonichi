-- Phase 8A: FTS for tasks, calendar events, projects; index lifecycle metadata

CREATE VIRTUAL TABLE IF NOT EXISTS tasks_fts USING fts5(
  task_id UNINDEXED,
  title,
  description,
  tokenize = 'unicode61'
);

CREATE VIRTUAL TABLE IF NOT EXISTS calendar_events_fts USING fts5(
  event_id UNINDEXED,
  title,
  description,
  tokenize = 'unicode61'
);

CREATE VIRTUAL TABLE IF NOT EXISTS projects_fts USING fts5(
  project_id UNINDEXED,
  name,
  description,
  tokenize = 'unicode61'
);

CREATE TABLE IF NOT EXISTS search_index_state (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL,
  updated_at TEXT NOT NULL
);