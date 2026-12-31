-- Phase 9B: backup destinations, schedule, retention policy.

CREATE TABLE IF NOT EXISTS backup_destinations (
  id TEXT PRIMARY KEY NOT NULL,
  path TEXT NOT NULL,
  label TEXT,
  enabled INTEGER NOT NULL DEFAULT 1,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_backup_destinations_sort ON backup_destinations(sort_order, label);

CREATE TABLE IF NOT EXISTS backup_schedule (
  id TEXT PRIMARY KEY NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0,
  frequency TEXT NOT NULL DEFAULT 'daily',
  weekdays_json TEXT,
  day_of_month INTEGER,
  interval_hours INTEGER,
  run_on_exit INTEGER NOT NULL DEFAULT 0,
  run_missed_on_startup INTEGER NOT NULL DEFAULT 1,
  notify_on_success INTEGER NOT NULL DEFAULT 0,
  notify_on_failure INTEGER NOT NULL DEFAULT 1,
  last_run_at TEXT,
  last_success_at TEXT,
  updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO backup_schedule (id, enabled, frequency, updated_at)
VALUES ('default', 0, 'daily', datetime('now'));

CREATE TABLE IF NOT EXISTS backup_retention_policy (
  id TEXT PRIMARY KEY NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0,
  keep_recent_count INTEGER NOT NULL DEFAULT 10,
  keep_daily_days INTEGER NOT NULL DEFAULT 7,
  keep_weekly_weeks INTEGER NOT NULL DEFAULT 4,
  keep_monthly_months INTEGER NOT NULL DEFAULT 6,
  max_total_bytes INTEGER,
  updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO backup_retention_policy (id, enabled, updated_at)
VALUES ('default', 0, datetime('now'));
