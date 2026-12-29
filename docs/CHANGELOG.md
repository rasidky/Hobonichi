---
tags: [hobonichi, changelog]
---

# Changelog

All notable changes to the **Hobonichi application project** (not user data).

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