-- Hobonichi migration 003: notes feature support
-- Adds favorites, disk content hash (external-change detection) and lookup indexes.

ALTER TABLE notes ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE notes ADD COLUMN content_hash TEXT NOT NULL DEFAULT '';
-- Short plain-text preview kept in sync with the Markdown file on every save,
-- so note lists do not need to read every file from disk.
ALTER TABLE notes ADD COLUMN excerpt TEXT NOT NULL DEFAULT '';

CREATE INDEX IF NOT EXISTS idx_tag_links_tag ON tag_links(tag_id);

CREATE INDEX IF NOT EXISTS idx_notes_folder ON notes(folder_id);
CREATE INDEX IF NOT EXISTS idx_notes_deleted ON notes(deleted_at);
CREATE INDEX IF NOT EXISTS idx_notes_updated ON notes(updated_at);
CREATE INDEX IF NOT EXISTS idx_note_folders_parent ON note_folders(parent_id);
CREATE INDEX IF NOT EXISTS idx_tag_links_entity ON tag_links(entity_type, entity_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_tags_name_nocase ON tags(name COLLATE NOCASE);
