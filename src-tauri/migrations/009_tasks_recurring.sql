-- Phase 4B: recurring tasks + desktop reminder metadata

ALTER TABLE tasks ADD COLUMN recurrence_rule TEXT;
ALTER TABLE tasks ADD COLUMN reminder_minutes INTEGER;
ALTER TABLE tasks ADD COLUMN reminder_fired_for_due TEXT;

CREATE INDEX IF NOT EXISTS idx_tasks_recurrence ON tasks(recurrence_rule) WHERE recurrence_rule IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_tasks_reminder ON tasks(reminder_minutes, due_at) WHERE reminder_minutes IS NOT NULL AND deleted_at IS NULL;