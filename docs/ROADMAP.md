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

**Next:** Phase 4B (recurring tasks + reminders) after you verify 4A on Windows.

## Phase 4B — Recurring tasks & reminders (planned)

## Phase 5 — SQL script library

- CodeMirror 6, dialects Oracle/MySQL/Postgres
- Version history, clipboard, import/export `.sql`

## Phase 6 — File vault

- Register attachments, open with OS default app

## Phase 7 — Journal, calendar, backup & polish

- Daily journal, calendar, ZIP backup/restore, real global search, kanban

---

**Next:** Verify Phase 4A, then approve Phase 4B (recurrence + notifications).