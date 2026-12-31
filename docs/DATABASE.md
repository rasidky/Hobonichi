---
tags: [hobonichi, database, sqlite]
---

# Database

Engine: **SQLite 3** via `rusqlite` (bundled). File: `.hobonichi/hobonichi.db` inside the workspace root.

## Pragmas (connection startup)

| Pragma | Value | Why |
|--------|-------|-----|
| `journal_mode` | WAL | Better concurrent read/write for desktop |
| `synchronous` | NORMAL | Balance durability and speed |
| `busy_timeout` | 5000 ms | Wait on locks instead of failing instantly |
| `foreign_keys` | ON | Enforce referential integrity |

## Migrations

SQL files live in `src-tauri/migrations/`. Rust embeds them at compile time (`include_str!`) and applies pending versions in order.

| Version | File | Contents |
|---------|------|----------|
| `001_foundation` | `001_foundation.sql` | `schema_migrations`, `workspace_settings` |
| `002_core_schema` | `002_core_schema.sql` | Entity tables (notes, tasks, SQL, files, journal) — schema only |
| `003_notes` | `003_notes.sql` | Notes Phase 3 columns + indexes (`is_favorite`, `content_hash`, `excerpt`) |
| `004_tasks` | `004_tasks.sql` | Projects, task columns, `task_notes` |
| `005_sql` | `005_sql.sql` | SQL scripts metadata + `sql_scripts_fts` |
| `006_files` | `006_files.sql` | File vault columns, `files_fts`, link tables |
| `007_calendar_journal` | `007_calendar_journal.sql` | Calendar events, journal metadata/templates, `journal_entries_fts` |
| `008_search` | `008_search.sql` | `tasks_fts`, `calendar_events_fts`, `projects_fts`, `search_index_state` |
| `009_tasks_recurring` | `009_tasks_recurring.sql` | Task recurrence + reminder columns on `tasks` |
| `010_sql_polish` | `010_sql_polish.sql` | SQL versions, templates, archive reports, script–note/task links |
| `011_planner_polish` | `011_planner_polish.sql` | Habits, habit logs, mood entries, calendar reminder fire ledger |
| `012_search_polish` | `012_search_polish.sql` | `saved_searches` |
| `013_backup` | `013_backup.sql` | `backup_history` |
| `014_backup_automation` | `014_backup_automation.sql` | `backup_destinations`, `backup_schedule`, `backup_retention_policy` |

Ledger table:

```sql
CREATE TABLE schema_migrations (
  version TEXT PRIMARY KEY NOT NULL,
  applied_at TEXT NOT NULL
);
```

Adding migration `004_...sql`:

1. Create the file under `src-tauri/migrations/`.
2. Register it in `db/migrations.rs` (`MIGRATION_SCRIPTS`). The migration test asserts the embedded list length matches the applied rows, so update its expectation only if the test hard-codes the count.

## Notes (Phase 3 — active)

The **notes** feature is the first entity with real CRUD. Markdown bodies live on disk (`notes/<uuid>.md`); SQLite stores metadata, relations and the FTS index.

```sql
CREATE TABLE notes (
  id TEXT PRIMARY KEY NOT NULL,
  title TEXT NOT NULL,
  file_path TEXT NOT NULL UNIQUE,   -- just "<uuid>.md"; resolved under workspace notes/
  folder_id TEXT REFERENCES note_folders(id),
  is_pinned INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT,                   -- non-NULL = in trash
  is_favorite INTEGER NOT NULL DEFAULT 0,   -- 003
  content_hash TEXT NOT NULL DEFAULT '',    -- 003, SHA-256 hex of LF-normalized body
  excerpt TEXT NOT NULL DEFAULT ''          -- 003, plain-text preview (≤160 chars)
);
```

### Supporting tables

| Table | Columns | Notes |
|-------|---------|-------|
| `note_folders` | `id, name, parent_id, sort_order` | Nested folders; `parent_id` self-reference |
| `tags` | `id, name, color` | `name` unique case-insensitively (`idx_tags_name_nocase`); `color` `#rrggbb` or NULL |
| `tag_links` | `tag_id, entity_type, entity_id` | Polymorphic; notes use `entity_type = 'note'`; `ON DELETE CASCADE` from tags |
| `notes_fts` | FTS5 virtual: `note_id UNINDEXED, title, body`, tokenizer `porter unicode61` | Manually kept in sync |

### Indexes added by 003

`idx_notes_folder(notes.folder_id)`, `idx_notes_deleted(notes.deleted_at)`, `idx_notes_updated(notes.updated_at)`, `idx_note_folders_parent(note_folders.parent_id)`, `idx_tag_links_entity(tag_links.entity_type, tag_links.entity_id)`, `idx_tag_links_tag(tag_links.tag_id)`, `idx_tags_name_nocase(tags.name COLLATE NOCASE)` (unique).

### Why metadata in SQLite and bodies on disk

- Markdown files are plain UTF-8 `.md`, readable/editable outside Hobonichi (sync tools, other editors).
- Lists, filters and search read only SQLite (title, excerpt, tags, counts) — no directory scan on every keystroke.
- Writes are atomic (`<uuid>.md.tmp` → `fsync` → rename), so a crash never leaves a half-written note. See ADR-007.

### Consistency rules

- `content_hash` stores SHA-256 of the body with CRLF normalized to LF.
- On save (`notes_save`): compare the caller's `base_hash` with `content_hash` and the current disk hash. Any mismatch → `external_change` error unless `force = true`. See ADR-009.
- On open (`notes_get`): if the disk hash differs from `content_hash`, the disk content wins; `title`, `excerpt`, `content_hash`, `updated_at` and the FTS row are resynced from the file and `externalChange: true` is returned.
- Trash (`deleted_at`) keeps the file on disk; restore puts it back in place; purge and empty-trash remove the file, FTS row, tag links and note row.
- A missing file on `notes_get` is `not_found`; `notes_restore` fails `not_found` if the file is gone.
- Deleting a folder re-parents child folders and moves notes to the folder's parent (`folder_id` becomes the parent, or NULL at root).

### FTS sync strategy

- `notes_fts` is **not** trigger-driven; Rust keeps it in sync:
  - create → insert row;
  - successful save → delete row for `note_id` + insert title/body;
  - trash? No — trashing keeps the row; search filters trashed notes out by joining `notes.deleted_at IS NULL` (unless `include_trash`);
  - purge / empty trash → delete rows.
- At startup `workspace::initialize` calls `service::sync_index_if_needed`: if the FTS row count differs from the note row count, `reindex_all` rebuilds every row from DB titles + files on disk.
- Query safety: user input is turned into quoted prefix terms (`"word"*`) — FTS operators typed by the user are never interpreted (ADR-008).
- Ranking: `bm25(notes_fts)`; snippet: `snippet(notes_fts, -1, char(1), char(2), '…', 16)`; limit 100.

## SQL scripts (Phase 5A)

- Bodies: `workspace/sql/<uuid>.sql` (LF UTF-8, atomic writes); `sql_scripts.file_path`, `content_hash`, `description`, `dialect`, `db_version`, favorites/trash/archive mirrors notes.
- Folders: `sql_categories` (nested `parent_id`); exposed as `folder_id` on scripts.
- Tags: `tag_links` with `entity_type = 'sql_script'`.
- FTS: `sql_scripts_fts` (title, description, body); startup sync via `features/sql/service::sync_index_if_needed`.
- **sql_script_versions** (Phase 5B / `010_sql_polish.sql`) — snapshot before save when title, description, dialect, `db_version`, body, or hash changes; stores metadata + body + `content_hash`; list capped at 50; restore overwrites current script (new version of prior state).
- **sql_templates** — named `body_template`, dialect, optional `db_version`; `is_system` for seeded starters; soft-delete via `deleted_at`.
- **sql_archive_daily_reports** — one row per `archive_date` (client local `YYYY-MM-DD`) with `script_count` after daily archive.
- **sql_script_notes** / **sql_script_tasks** — many-to-many links to notes and tasks.

## Files (Phase 6A)

Managed copies live under `workspace/attachments/<uuid>.<ext>`; referenced rows store an absolute `file_path` on disk plus `ref_status` when the target is missing. SQLite holds metadata, SHA-256 `content_hash`, FTS, and relations — not document bodies for search beyond names/descriptions.

- Folders: existing `file_categories` table (`category_id` on `files`; API exposes `folder_id`).
- Tags: `tag_links` with `entity_type = 'file'`.
- FTS: `files_fts` (`display_name`, `original_filename`, `description`); startup sync via `features/files/service::sync_index_if_needed`.
- Archive: `archive_date` / `reporting_date` (logical archive, not filesystem mtime).
- Trash: `deleted_at`; purge removes managed bytes only (referenced originals are never deleted by the app).
- Links: `file_notes`, `file_tasks`, `file_sql_scripts` (import may optionally create note/SQL links for `.md` / `.sql`; Phase 6B UI link/unlink via IPC).
- Preview: no extra tables; `files_preview` reads bytes from resolved `absolute_path` (managed under `attachments/` or referenced path).
- Dashboard: `dashboard_file_stats` aggregates from `files` + recursive size of `workspace/attachments/`.

## Planner (Phase 7B)

- **habits** — named trackers with `sort_order`, optional `archived_at`.
- **habit_logs** — `(habit_id, log_date)` completion flag per local day.
- **mood_entries** — one row per `entry_date`, `mood` 1–5, optional note text.
- **calendar_reminder_fires** — dedupe ledger for native event reminders per occurrence and lead time.

Activity timeline and dashboard planner stats read from existing entity `updated_at` columns plus the tables above; no separate timeline table.

## Other entity tables

- **tasks** — Phase 4A (see migration `004_tasks.sql`)
- **journal_entries** — daily journal by `entry_date`
- **activity_log** — federated audit rows (also used in timeline queries)

### Backup automation (Phase 9B)

- **backup_destinations** — external folders for scheduled/manual copies (`enabled`, `sort_order`).
- **backup_schedule** — single row `id = 'default'`: frequency (`daily` | `weekdays` | `weekly` | `monthly` | `interval_hours`), optional `weekdays_json`, `day_of_month`, `interval_hours`, `run_on_exit`, `run_missed_on_startup`, notification flags, `last_run_at` / `last_success_at`.
- **backup_retention_policy** — single row `id = 'default'`: bucket counts (`keep_recent_count`, `keep_daily_days`, `keep_weekly_weeks`, `keep_monthly_months`), optional `max_total_bytes`.

Workspace root override for portability is **not** in SQLite — see `%APPDATA%/Hobonichi/workspace-root.txt`.

See `src-tauri/migrations/` (`002` core through `014_backup_automation`) for canonical DDL.

## Keys and time

- Primary keys: `TEXT` UUIDs v4 (generated in Rust, `uuid` crate).
- Timestamps: ISO-8601/RFC3339 in UTC with millisecond precision (`chrono::Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)`).

## Obsidian

Link from your vault: `[[DATABASE]]` if this folder is in your Obsidian library.
