# Hobonichi — agent context

Offline-first personal productivity desktop app (Tauri 2 + Vue 3 + Rust + SQLite).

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
- Phase 3 done: Notes is the only feature with CRUD. Dashboard data is still mocked; Tasks, SQL Scripts, Files, Calendar, Journal are placeholders — do not build ahead.

## Notes feature map

- Rust: `features/notes/{models,fs,repo,service}.rs`, commands in `ipc/notes.rs`, migration `003_notes.sql`.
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
