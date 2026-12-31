---
tags: [hobonichi, changelog]
---

# Changelog

All notable changes to the **Hobonichi application project** (not user data).

## [0.15.0] — 2026-12-31

### Phase 9C — Advanced backup

**Rust**

- Optional encrypted archives (`MHBKENC1`, AES-256-GCM + Argon2id); sidecar manifest unchanged for discovery.
- Incremental backups chained via manifest `parent_backup_id` / `chain_root_id`; restore resolves the chain.
- Selective restore via `RestoreScope` (database, file trees, workspace settings, UI prefs).
- Tests: `encrypt_decrypt_roundtrip`, `encrypted_backup_restore_roundtrip`.

**Frontend**

- Settings → Backup & recovery: full/incremental mode, parent archive picker, encryption password, restore scope checkboxes, encrypted column in history.

## [0.14.0] — 2026-12-30

### Phase 9B — Backup automation

**Rust / SQLite**

- Migration `014_backup_automation.sql`: `backup_destinations`, `backup_schedule`, `backup_retention_policy`.
- Scheduler (daily/weekdays/weekly/monthly/interval), startup missed-run catch-up, `backup_poll_scheduler`.
- Retention preview/apply (recent/daily/weekly/monthly buckets, pins, max bytes; never delete sole verified backup).
- Integrity report IPC; workspace root override in app data (`workspace-root.txt`).

**Frontend**

- Settings → **Backup automation** (schedule, destinations, retention, integrity, workspace folder).
- `useScheduledBackups` in app shell: 5 min poll, optional backup on window close.

## [0.13.0] — 2026-12-30

### Phase 9A — Backup & restore essentials

**Rust / SQLite**

- Migration `013_backup.sql`; backup service (ZIP manifest v1, SQLite backup API, verify, restore queue).
- Pre-migration safety backups; pending restore on next startup.

**Frontend**

- Settings → Backup & recovery; `/recovery` health and archive scan.

## [0.12.0] — 2026-12-30

### Phase 8B — Command palette & search polish

**Rust / SQLite**

- Migration `012_search_polish.sql`: `saved_searches`.
- `query_parse` + `GlobalSearchFilters` in repo queries; saved search CRUD; `global_search_benchmark`.
- Full reindex enables optional file body text in FTS.

**Frontend**

- `CommandPaletteDialog` (`Ctrl+Shift+P`); commands for navigation, search, reindex, theme, benchmark.
- Global search: saved searches, query syntax hint, advanced tokens in the query string.

## [0.11.0] — 2026-12-30

### Phase 7B — Planner polish

**Rust / SQLite**

- Migration `011_planner_polish.sql`: `habits`, `habit_logs`, `mood_entries`, `calendar_reminder_fires`.
- Planner service/repo: habit CRUD + toggle, mood per date, federated `activity_timeline`, `dashboard_planner_stats`, review journal from system templates.
- Calendar: minimal ICS parse/write (`features/calendar/ics.rs`), `calendar_import_ics` / `calendar_export_ics`, `calendar_poll_event_reminders` with occurrence expansion.

**Frontend**

- Today: habits, mood slider, activity timeline with deep links.
- Calendar: Import/Export ICS header actions; `useCalendarReminders` poll in app shell.
- Journal: Weekly/monthly review buttons.
- Dashboard: planner card via `useDashboardPlannerStats`.

## [0.10.0] — 2026-12-30

### Phase 6B — File previews & polish

**Rust**

- `files_preview` with kind detection (image, PDF, text, spreadsheet hint).
- Link/unlink IPC for notes, tasks, SQL scripts; links included on `files_get`.
- `dashboard_file_stats`: active/favorites/trash/broken refs, managed byte sum, attachments dir size walk, recent files, extension breakdown.

**Frontend**

- `FilePreviewPane` + `FileLinksPanel` in Files workspace.
- Dashboard file library card via `useDashboardFileStats`.

## [0.9.0] — 2026-12-30

### Phase 5B — SQL polish

**Rust / SQLite**

- Migration `010_sql_polish.sql`: extended `sql_script_versions`; `sql_templates`, `sql_archive_daily_reports`, `sql_script_notes`, `sql_script_tasks`.
- Version row inserted on content/metadata change before save; restore via IPC.
- Starter SQL templates; `create_script_from_template` substitutes `{{date}}` from client local date.
- Daily archive sets `archived_at` on scripts updated on that local date; `sql_unarchive`.
- IPC: versions, templates, archive, link/unlink note & task, `dashboard_sql_stats`.

**Frontend**

- SQL workspace: version history panel with line diff, templates dialog, archive mode, daily archive action, notes/tasks links panel, read-only archived scripts.
- Dashboard: live SQL stats card via `useDashboardSqlStats`.

## [0.8.0] — 2026-12-30

### Phase 4B — Recurring tasks & desktop reminders

**Rust / SQLite**

- Migration `009_tasks_recurring`: `tasks.recurrence_rule`, `reminder_minutes`, `reminder_fired_for_due`.
- Shared calendar recurrence JSON; `next_due_after_complete` rolls parent tasks forward on complete (update + kanban).
- IPC `tasks_poll_reminders`; `tauri-plugin-notification` registered for OS delivery.

**Frontend**

- Task detail: repeat preset + reminder lead time; list/kanban badges.
- `useTaskReminders` in app shell polls every 60s and shows native notifications when permitted.

## [0.7.0] — 2026-12-30

### Phase 7A — Calendar, daily journal, Today workspace

**Rust / SQLite**

- Migration `007_calendar_journal`: `calendar_events`, categories, reminders, journal extensions, `journal_templates`, `journal_entries_fts`.
- Domains `features/calendar`, `features/journal`, `features/planner`; IPC commands; journal markdown under `workspace/journal/`.

**Frontend**

- `CalendarWorkspaceView`, `JournalWorkspaceView`, `TodayWorkspaceView` (`/today`); calendar prefs in `localStorage`.

**Not in 7A:** timeline, reviews, habits/mood, ICS, OS notification delivery (Phase 7B).

### Phase 8A — Global search & unified FTS

**Rust / SQLite**

- Migration `008_search`: `tasks_fts`, `calendar_events_fts`, `projects_fts`, `search_index_state`.
- `features/search` federates module FTS tables, merges/ranks hits, `sync_derived_indices` on bootstrap and before search; incremental FTS on task/event/project CRUD.
- IPC: `global_search`, `global_search_reindex`, `global_search_index_status`.

**Frontend**

- `GlobalSearchDialog` (`Ctrl+K`): debounced query, entity filters, archived/trash toggles, snippet highlights, keyboard navigation.
- Deep links from results via route query (`note`, `script`, `file`, `date`, `task`, `project`, `event`).

**Not in 8A:** command palette, fuzzy command matching, advanced query syntax (`after:`/`ext:`), saved searches, document body indexing for files (Phase 8B).

## [0.6.0] — 2026-12-29

### Phase 6A — Local file library & archive metadata

**Rust / SQLite**

- Migration `006_files`: extended `files` columns, `files_fts`, junction tables `file_notes` / `file_tasks` / `file_sql_scripts`.
- `features/files` domain + `ipc/files.rs` (folders, import directory, duplicate policy, trash, export, reference refresh, open/reveal).

**Frontend**

- `FilesWorkspaceView`: sidebar filters (all, favorites, archive, trash, folders), list/grid, detail metadata, import options (managed/referenced, link `.md`/`.sql`).
- Pinia `filesStore`, typed `filesApi`; reuses global tags from notes API.

**Not in 6A:** document preview, storage dashboard, cross-module link UI (Phase 6B).

## [0.5.0] — 2026-12-29

### Phase 5A — SQL Script Manager (library + editor)

**Rust / SQLite**

- Migration `005_sql`: `sql_scripts` metadata columns, indexes, FTS5 `sql_scripts_fts`.
- `features/sql` domain + `ipc/sql.rs` (folders, CRUD, trash, tags, search, import/export, index sync on boot).

**Frontend**

- `SqlWorkspaceView`: sidebar (folders, dialect filter, tags), script list with FTS search, multi-tab editor.
- CodeMirror 6 SQL editor with dialect highlighting; metadata (title, description, dialect, DB version); ~1 s auto-save.
- Import/export `.sql` via dialog; local credential hint banner (no network).

**Not in 5A:** version history, diff, templates, daily archive, notes/tasks integration, dashboard SQL widgets (Phase 5B).

## [0.4.0] — 2026-12-29

### Phase 4A — Tasks, Kanban, projects, dashboard

**Branding:** user-facing **MyHobonichi — Your Daily Workspace** (identifier `com.hobonichi.app` unchanged).

**Rust / SQLite**

- Migration `004_tasks`: `projects`, `task_notes`, task columns (`project_id`, `start_at`, `archived_at`, `deleted_at`) + indexes.
- `features/tasks` domain + `ipc/tasks.rs` (projects, tasks, subtasks, reorder, tags, note links, dashboard stats).
- Reuses `tags` / `tag_links` with `entity_type = 'task'`.

**Frontend**

- `TasksWorkspaceView`: list + Kanban, views (inbox/today/…), projects, detail panel, subtasks, note linking, stationery palette tokens.
- Dashboard task cards from SQLite via `dashboard_task_stats`.
- Notes editor shows linked tasks; tasks can open linked notes.

**Not in 4A:** recurring tasks, reminders/notifications (Phase 4B).

## [0.3.0] — 2026-12-29

### Phase 3 — Notes management & Markdown editor

**Rust / SQLite**

- Migration `003_notes`: `notes.is_favorite`, `notes.content_hash`, `notes.excerpt` + lookup/unique indexes.
- New `features/notes` domain: `models` (camelCase DTOs), `fs` (validated paths, atomic writes, SHA-256), `repo` (parameterized SQL, FTS5 sync), `service` (rules: create/save/conflict detection, trash lifecycle, folders, tags, search, import/export, reindex).
- `core/error.rs`: `AppError` → `CommandError { code, message }` with codes `database_error`, `io_error`, `validation_error`, `not_found`, `conflict`, `external_change`, `forbidden`, `app_error`.
- `ipc/notes.rs`: 23 commands (notes, folders, tags, search, import/export) registered in `lib.rs`.
- Startup FTS self-heal (`sync_index_if_needed`) in `workspace/bootstrap.rs`.
- `tauri-plugin-dialog` (capabilities `dialog:allow-open`, `dialog:allow-save`), `sha2`, `uuid` v4 dependencies.
- 32 domain unit tests (fs, repo, service).

**Frontend**

- `NotesWorkspaceView`: resizable 3-panel workspace (library · list · editor), narrow-window mode, keyboard shortcuts (`Ctrl+N`, `Ctrl+Shift+N`, `Esc`), debounced FTS search.
- `notesStore` (Pinia): views, selection, draft, ~1 s auto-save debounce, in-flight save chaining, conflict state, import/export.
- Editor: CodeMirror 6 (`MarkdownEditor`) with Markdown + embedded SQL/Rust/Python/JS/JSON/Bash highlighting, undo/redo, `Ctrl+S`; `markdown-it` + DOMPurify preview (`MarkdownPreview`); edit / split / preview with scroll sync; word/char count.
- `NotesSidebar` + `FolderTree`: All notes, Favorites, Trash, No folder, nested folders, tags with inline creation and colors.
- `NotesList`: excerpts / highlighted search snippets, pin, favorite, tags, context menus.
- `EditorPane`: title, tags popover, duplicate, export, move to trash/restore/purge, external-change and conflict banners.
- Dialogs `NameDialog`, `ConfirmDialog`; `ContextMenu` component; `HiDropdown` gained a custom `#trigger` slot.
- Notes layout preferences persisted in `localStorage`.
- Docs: README, ARCHITECTURE, DATABASE, ROADMAP, DECISIONS (ADR-007…012), CHANGELOG; versions bumped to 0.3.0.

## [0.2.0] — 2026-12-29

### Phase 2 — Application shell & UI foundation

- App shell: collapsible sidebar, top bar, status bar, error banner.
- Navigation for Dashboard, Notes, Tasks, SQL Scripts, Files, Calendar, Daily Journal, Settings.
- Shared UI kit under `src/shared/ui/` (`HiButton`, `HiInput`, `HiCard`, `HiDialog`, `HiDropdown`, `HiEmptyState`, `HiLoadingOverlay`).
- Pinia stores: `ui` (sidebar, search, loading), `error` (global banner).
- Dashboard mock widgets; Phase 1 foundation IPC preserved (collapsible section).
- Global search placeholder (`Ctrl+K`); shortcuts `Ctrl+B`, `Ctrl+,`, `Ctrl+1–7`.
- `@lucide/vue` icons; theme `light` / `dark` / `system`.
- `tauri-plugin-window-state` for window geometry persistence.
- `CLAUDE.md` and updated `ARCHITECTURE` / `ROADMAP` / `DECISIONS`.

## [0.1.0] — 2026-12-29

### Phase 1 — Foundation

- Tauri 2 + Vue 3 + TypeScript + Vite project scaffold.
- Rust modules: `core`, `db`, `workspace`, `ipc`.
- SQLite with WAL; migrations `001_foundation`, `002_core_schema`.
- Workspace directories under `%APPDATA%\Hobonichi\workspace`.
- IPC `get_foundation_status`.
- Documentation: `ARCHITECTURE`, `DATABASE`, `ROADMAP`, `DECISIONS`, `CHANGELOG`.