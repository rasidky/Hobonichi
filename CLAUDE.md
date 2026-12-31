# Hobonichi — agent context

**MyHobonichi** — Your Daily Workspace. Offline-first personal productivity desktop app (Tauri 2 + Vue 3 + Rust + SQLite). User-facing name is MyHobonichi; keep `com.hobonichi.app` and workspace paths unchanged.

## Layout

- `src/app/` — shell: router, layouts, global stores (`theme`, `ui`, `error`)
- `src/shared/ui/` — reusable `Hi*` components (no business logic)
- `src/features/<name>/` — feature modules (`views`, `components`, `stores`, `api`, `utils`, `composables`)
- `src-tauri/src/` — `core`, `db`, `workspace`, `features/<name>`, `ipc`

## Conventions

- IPC commands return `Result<T, CommandError>`; `CommandError { code, message }`; frontend uses `useErrorStore().report()` and reads `code` for special cases (`external_change`).
- All note DTOs/inputs use `#[serde(rename_all = "camelCase")]` on the Rust side; JS payloads use camelCase keys.
- Errors: `AppError::validation / not_found / conflict / external_change / forbidden / msg`.
- SQL is always parameterized; FTS queries go through `repo::build_fts_query` (quoted prefix terms, never raw user syntax).
- Note file names are validated (`[A-Za-z0-9._-]`, `.md`, no traversal) and resolved under `paths.notes`; `notes.file_path` is only `<uuid>.md`.
- Atomic writes only (`fs::write_atomic`: tmp file → sync_all → rename).
- Body lives on disk (LF-normalized UTF-8); SQLite stores metadata, `content_hash` (SHA-256 hex), `excerpt`, FTS rows — keep them in sync in `features/notes/service.rs`.
- Theme: `localStorage` key `hobonichi.theme` (`light` | `dark` | `system`); sidebar `hobonichi.sidebar.collapsed`.
- Notes UI prefs: `hobonichi.notes.mode`, `hobonichi.notes.language`, `hobonichi.notes.sidebar.visible`, `hobonichi.notes.layout`, `hobonichi.notes.width.sidebar`, `hobonichi.notes.width.list`.
- Phase 3: Notes CRUD. Phase 4A: Tasks CRUD, list/kanban, projects, subtasks, tags, note links, dashboard task stats. Phase 4B: task recurrence + `tasks_poll_reminders` + `tauri-plugin-notification` (`009_tasks_recurring`). Phase 5A: SQL scripts CRUD, folders/tags, FTS search, import/export, CodeMirror SQL editor (no DB execution). Phase 5B: script version snapshots on save, templates (`{{date}}`), daily archive, note/task links, `dashboard_sql_stats` (`010_sql_polish.sql`). Phase 6A: file library — managed copies under `workspace/attachments/` or referenced external paths; folders, tags, archive dates, SHA-256 duplicate policy, FTS metadata search, import/export, trash, open/reveal via OS (no in-app preview). Phase 6B: in-app preview (image/PDF/text), note/task/SQL link UI, `files_preview`, `dashboard_file_stats`. Phase 7A: calendar, journal (`journal/*.md`), Today `/today`. Phase 7B: habits/mood (`011_planner_polish.sql`), activity timeline, review journals, ICS import/export, `calendar_poll_reminders`, `dashboard_planner_stats`. Phase 8A: global search (`features/search`), FTS for tasks/events/projects (`008_search`), `GlobalSearchDialog` (`Ctrl+K`), deep links via route query. Phase 8B: command palette (`Ctrl+Shift+P`), query parser, saved searches (`012_search_polish.sql`), file content reindex, benchmark IPC. Phase 9A: full workspace ZIP backup/restore (`features/backup`, `013_backup.sql`), pre-migration safety backup, `/recovery`. Phase 9B: scheduled backups, retention, destinations, integrity report, workspace root portability (`014_backup_automation.sql`), `useScheduledBackups` + Settings **Backup automation**. Phase 9C: optional AES-256-GCM encryption (Argon2id passphrase), incremental chains (`parent_backup_id` / `chain_root_id`), selective restore scope, Settings backup UI extensions.

## Notes feature map

- Rust notes: `features/notes/…`, `ipc/notes.rs`, migration `003_notes.sql`.
- Rust tasks: `features/tasks/{models,repo,service}.rs`, `ipc/tasks.rs`, migrations `004_tasks.sql`, `009_tasks_recurring.sql` (`recurrence_rule`, `reminder_minutes`, `reminder_fired_for_due`).
- Frontend tasks: `useTaskReminders` (`AppLayout.vue`), recurrence helpers `features/tasks/utils/recurrence.ts`.
- Rust SQL: `features/sql/{fs,models,repo,service}.rs`, `ipc/sql.rs`, migrations `005_sql.sql`, `010_sql_polish.sql`; scripts on disk under `paths.sql` (`workspace/sql/`), tag entity `sql_script`; junction `sql_script_notes`, `sql_script_tasks`.
- Rust files: `features/files/{fs,models,repo,service}.rs`, `ipc/files.rs`, migration `006_files.sql`; managed bytes under `paths.attachments` (`workspace/attachments/`), tag entity `file`; junction `file_notes`, `file_tasks`, `file_sql_scripts`; IPC link/unlink + preview + `dashboard_file_stats`.
- Frontend SQL: `src/features/sql/views/SqlWorkspaceView.vue`, `stores/sqlStore.ts`, `api/sqlApi.ts`, `shared/types/sql.ts`.
- Frontend files: `src/features/files/views/FilesWorkspaceView.vue`, `stores/filesStore.ts`, `api/filesApi.ts`, `shared/types/files.ts`.
- Rust calendar/journal/planner: `features/calendar/{ics,…}`, `features/journal`, `features/planner/{models,repo,service}`, `ipc/{calendar,journal,planner}.rs`, migrations `007_calendar_journal.sql`, `011_planner_polish.sql`; journal bodies under `paths.journal`.
- Frontend: `CalendarWorkspaceView` (ICS), `JournalWorkspaceView` (reviews), `TodayWorkspaceView` (habits/mood/timeline), `useCalendarReminders` + `useTaskReminders` in `AppLayout.vue`, `useDashboardPlannerStats`.
- Rust search: `features/search/{models,repo,service}.rs`, `ipc/search.rs`, migration `008_search.sql`.
- Rust backup: `features/backup/` (`config_repo`, `scheduler`, `retention`, `integrity`, `portability`), `ipc/backup.rs`, migrations `013_backup.sql`, `014_backup_automation.sql`; docs `docs/BACKUP_AND_RESTORE.md`.
- Frontend backup: `BackupRecoveryPanel`, `BackupAutomationPanel`, `useScheduledBackups`, `features/backup/api/backupApi.ts`.
- Frontend search: `GlobalSearchDialog.vue`, `CommandPaletteDialog.vue`, `features/command-palette/commands.ts`, `features/search/api/searchApi.ts`, `utils/{snippet,navigate}.ts`, `shared/types/search.ts`.
- Frontend: `src/features/notes/views/NotesWorkspaceView.vue` (orchestrator), `stores/notesStore.ts`, `api/notesApi.ts`, `components/*`, `utils/markdown.ts`, `shared/types/notes.ts`.
- Editor: CodeMirror 6 (`MarkdownEditor.vue`); preview: `markdown-it` + DOMPurify (`MarkdownPreview.vue`). File pickers: `@tauri-apps/plugin-dialog`.

## Docs

See `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/DATABASE.md`, `docs/DECISIONS.md`.

## Verify

```bash
npm install
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

Phase 1 IPC `get_foundation_status` must still work (dashboard collapsible + Settings). Phase 3 manual checklist is in README (“Verify Phase 3”).
