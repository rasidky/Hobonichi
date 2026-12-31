---
tags: [hobonichi, roadmap]
---

# Roadmap

## Phase 1 — Foundation ✅

- [x] Tauri 2 + Vue 3 + Vite + TypeScript scaffold
- [x] Workspace bootstrap (folders + default path)
- [x] SQLite connection + migrations
- [x] IPC `get_foundation_status`
- [x] Development documentation

**Exit criteria:** `npm run tauri dev` shows foundation status with migrations `001_foundation`, `002_core_schema`.

## Phase 2 — Application shell & UI foundation ✅

- [x] Collapsible sidebar, top bar, status bar, main content region
- [x] Routes: Dashboard, Notes, Tasks, SQL Scripts, Files, Calendar, Journal, Settings
- [x] Reusable `Hi*` UI components (button, input, card, dialog, dropdown, empty state)
- [x] Theme light / dark / system (persistent)
- [x] Dashboard with **mock** summaries (tasks, notes, SQL, quick actions)
- [x] Global search dialog placeholder (`Ctrl+K`)
- [x] Keyboard shortcuts (navigation, sidebar, settings)
- [x] Window size/position persist (`tauri-plugin-window-state`)
- [x] Loading overlay + centralized error banner

**Exit criteria:** Navigate all sections; `get_foundation_status` still works from Dashboard (collapsible) and Settings; window restores after restart.

## Phase 3 — Notes management & Markdown editor ✅

- [x] Notes CRUD: Markdown bodies on disk `notes/<uuid>.md`, metadata in SQLite (UUIDs)
- [x] Auto-save (~1 s debounce), `Ctrl+S` save now, save-state indicator
- [x] Folders (nested), tags (colors, assignment), pin, favorite
- [x] Trash: soft delete, restore, permanent delete, empty trash
- [x] Duplicate note, move to folder
- [x] Markdown editor: edit / split / preview; CodeMirror 6 with syntax highlighting for SQL, Rust, Python, JavaScript, JSON, Bash; undo/redo; word/char count
- [x] Sanitized HTML preview (`markdown-it` + DOMPurify)
- [x] Atomic file writes, SHA-256 content hash, external-change detection + conflict resolution
- [x] FTS5 search with highlighted snippets; startup index self-heal
- [x] Import Markdown files, export note / notes to folder (dialog plugin)
- [x] Rust: `features/notes/{models,fs,repo,service}`, `ipc/notes.rs`, migration `003_notes`
- [x] Pinia `notesStore`, typed `notesApi`, resizable 3-panel workspace, context menus, loading/empty/error states
- [x] Docs updated (ARCHITECTURE, DATABASE, DECISIONS, CHANGELOG, README)

**Exit criteria:** create/edit/save a note and find its `.md` under the workspace; folders, tags, pin, favorite, trash work; FTS search returns highlighted hits; editing the file outside the app is detected; import/export works; `npm run build` + `cargo test` pass.

## Phase 4A — Tasks, Kanban, projects, dashboard ✅

- [x] Task CRUD, subtasks, list views, Kanban, projects, tags, note links
- [x] Dashboard task widgets (today / overdue / upcoming / completed today / project progress)
- [x] MyHobonichi branding + stationery palette

## Phase 4B — Recurring tasks & reminders (done)

- [x] Recurrence JSON on parent tasks; roll `due_at` on complete
- [x] Reminder lead minutes + `reminder_fired_for_due` dedupe
- [x] IPC poll + `tauri-plugin-notification` from app shell
- Migration `009_tasks_recurring`, `tasks_poll_reminders`, Task detail UI

**Next:** Verify 6B on Windows before 7B / 8B (5B when convenient).

## Phase 5A — SQL script library (done)

- [x] CRUD scripts; bodies in `sql/<uuid>.sql`, metadata + FTS in SQLite
- [x] Folders (`sql_categories`), tags (`tag_links`, entity `sql_script`), favorites, trash
- [x] CodeMirror 6 SQL editor; dialects oracle/mysql/postgres/sqlite/mssql/generic
- [x] Search (FTS5), import/export `.sql`, auto-save, multi-tab editor
- **Not in 5A:** version history, diff, templates, daily archive, cross-feature links, dashboard (→ **Phase 5B**)

## Phase 5B — SQL polish (done)

- [x] Version snapshots on save; list/restore; line diff vs current in editor
- [x] SQL templates (starter pack + user CRUD); create script from template with `{{date}}`
- [x] Daily archive (`archived_at` for scripts updated on client local date); archive mode in sidebar
- [x] Links to notes and tasks (`sql_script_notes`, `sql_script_tasks`)
- [x] IPC `dashboard_sql_stats`; dashboard SQL card (counts, recent, dialect breakdown)
- Migration `010_sql_polish.sql`

## Phase 6A — Local file library (done)

- [x] Import files and recursive directories; managed (`attachments/`) or referenced paths
- [x] Folders/collections (`file_categories`), tags (`tag_links`, entity `file`), favorites, trash
- [x] Metadata, archive/reporting dates, project link, SHA-256 duplicate policy (`skip` / `keep_both` / `link`)
- [x] FTS5 search on names/descriptions; refresh broken references on boot
- [x] Export single/bulk; open with default app / reveal in Explorer (`tauri-plugin-opener`)
- [x] Optional import hooks: link `.md` → Notes, `.sql` → SQL scripts
- [x] Rust: `features/files`, `ipc/files.rs`, migration `006_files`; Pinia `filesStore`, `FilesWorkspaceView`
- **Not in 6A:** in-app preview (PDF/Excel/image), storage monitoring, dashboard file widgets, rich cross-module linking UI (→ **Phase 6B**)

## Phase 7A — Calendar, journal, Today (done)

- [x] Calendar workspace (month / week / day / agenda), categories, CRUD events, basic recurrence JSON
- [x] Task overlays on calendar (due/start), open task, create task for date
- [x] Daily journal — one entry per date, markdown on disk, templates, FTS, favorites
- [x] Today workspace route `/today` (events, tasks, journal shortcut)
- [x] Migration `007_calendar_journal`, IPC + Pinia stores
- **Not in 7A:** activity timeline, weekly/monthly reviews, habits/mood, ICS, native reminders, dashboard deep integration (→ **Phase 7B**)

## Phase 8A — Global search (done)

- Federated FTS5 across notes, SQL, files, journal, tasks, calendar events, projects; merge ranking in Rust.
- Overlay search (`Ctrl+K`), filters, recent queries; `global_search_reindex` for rebuild.
- **Not in 8A:** command palette, fuzzy actions, full query grammar, saved searches (→ **Phase 8B**).

## Phase 8B — Command palette & search polish (done)

- [x] `CommandPaletteDialog` (`Ctrl+Shift+P`), fuzzy command scoring, nav/theme/reindex actions
- [x] Query parser: `type:`, `tag:`, `project:`, `is:*`, `after:`/`before:`, `ext:`, `dialect:`
- [x] Saved searches (migration `012_search_polish.sql`); UI in global search
- [x] File content FTS on full reindex; `global_search_benchmark` IPC

## Phase 7B — Planner polish (done)

- [x] Habits + daily logs; mood (1–5) per date; migration `011_planner_polish.sql`
- [x] Activity timeline (notes, tasks, journal, events, files, SQL) via `planner_activity_timeline`
- [x] Weekly/monthly review journal via system templates + `planner_create_review_journal`
- [x] ICS import/export (`features/calendar/ics.rs`); `calendar_poll_reminders` + `calendar_reminder_fires`
- [x] Today workspace + dashboard planner card (`dashboard_planner_stats`)

## Phase 6B — File previews & polish (done)

- [x] In-app preview pane (image, PDF, text; spreadsheet/other fallback messages)
- [x] IPC `files_preview` (size-capped base64 for binary, text read for sources)
- [x] Link pickers for notes, tasks, SQL scripts (`file_*` junction tables)
- [x] IPC `dashboard_file_stats` (counts, managed bytes, attachments folder scan, recent, top extensions)
- [x] Dashboard file library card

## Phase 9A — Essential data protection (done)

- [x] Full workspace ZIP backup with manifest + SHA-256 verification
- [x] SQLite Online Backup API snapshot; manual backup UI; backup history
- [x] Safe restore (pre-restore safety backup, staging, apply on restart)
- [x] Pre-migration safety backup; basic recovery UI (`/recovery`)
- [x] DR test `full_backup_restore_roundtrip` (run `cargo test` on Windows)

## Phase 9B — Backup automation (done)

- [x] Multiple backup destinations (enabled paths, sort order)
- [x] Schedule: daily / weekdays / weekly / monthly / interval hours; run on exit; missed run on startup
- [x] Frontend poll (`backup_poll_scheduler`) while app is running
- [x] Retention policy preview + apply (pinned + last verified archive protected)
- [x] Integrity checker report (DB, dirs, managed files vs rows, destination reachability)
- [x] Workspace portability: configured root in app data (`portability_workspace_root_*` IPC)
- Migration `014_backup_automation.sql`

## Phase 9C — Advanced backup (done)

- [x] Optional passphrase encryption (AES-256-GCM envelope, Argon2id KDF)
- [x] Incremental backup chains (`parent_backup_id`, `chain_root_id`, restore resolution)
- [x] Selective restore (`RestoreScope` + UI checkboxes)
- [x] Settings backup UI: mode, parent picker, encryption, restore scope
- [x] DR tests: encrypted roundtrip + crypto unit tests

## Phase 7 — Journal, calendar, backup & polish

- Daily journal, calendar, ZIP backup/restore, real global search, kanban

---

**Next:** Verify Phase 9C on Windows (`npm run build`, `cd src-tauri && cargo test`).