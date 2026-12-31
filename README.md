# MyHobonichi

**Your Daily Workspace** — offline-first personal productivity desktop app (notes, tasks, SQL scripts, files, journal). **Phase 1–3** deliver notes; **Phase 4A** adds tasks/Kanban; **Phase 5A** adds the SQL Script Manager (editor + library, no query execution); **Phase 6A** adds a local file library (managed copies or external references, no in-app preview yet).

**Stack:** Tauri 2 · Rust · Vue 3 · Vite · TypeScript · Pinia · Vue Router · Tailwind CSS 4 · SQLite.

Target: **Windows 11**.

## Documentation

| Doc | Topic |
|-----|--------|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Layers, workspace layout, IPC, notes data flow |
| [docs/DATABASE.md](docs/DATABASE.md) | Migrations, schema, FTS index |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Phased delivery |
| [docs/DECISIONS.md](docs/DECISIONS.md) | ADRs |
| [docs/CHANGELOG.md](docs/CHANGELOG.md) | Project history |

## Windows 11 — prerequisites

1. **Node.js** LTS — [https://nodejs.org](https://nodejs.org)
2. **Rust** (stable) — [https://rustup.rs](https://rustup.rs)
   ```powershell
   rustc --version
   cargo --version
   ```
3. **Visual Studio Build Tools** — “Desktop development with C++” workload  
   [https://visualstudio.microsoft.com/visual-cpp-build-tools/](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
4. **WebView2** — usually preinstalled on Windows 11

Official checklist: [Tauri prerequisites](https://tauri.app/start/prerequisites/).

## Commands

Run from the project root (`E:\Workshops\Hobonichi`):

| Command | What it does |
|---------|----------------|
| `npm install` | Installs frontend dependencies (`package.json` → `node_modules/`). Needed again after Phase 3: CodeMirror, markdown-it, DOMPurify, dialog plugin. |
| `npm run dev` | Vite only at `http://localhost:1420` — **no Rust, no SQLite IPC**. |
| `npm run tauri dev` | Builds Rust (fetches `tauri-plugin-dialog`, `sha2`, `uuid`), opens desktop window, runs Vite — **use this for Hobonichi**. |
| `npm run build` | Typecheck (`vue-tsc`) + production frontend bundle → `dist/`. |
| `npm run tauri build` | Release installer/binary under `src-tauri/target/release/`. |
| `cd src-tauri && cargo test` | Rust unit tests (migrations, notes domain). |
| `cd src-tauri && cargo clippy` | Rust lint (optional). |

## Verify Phase 3 (checklist)

1. `npm install` — picks up CodeMirror 6, `markdown-it`, `dompurify`, `@tauri-apps/plugin-dialog`.
2. `npm run build` — must finish without errors.
3. `cd src-tauri && cargo test && cd ..` — all migration + notes tests pass (32 in the notes domain: fs, repo, service).
4. `npm run tauri dev` — window opens; the **Notes** section in the sidebar is now live (no placeholder).
5. **Notes:**
   - Create a note (`Ctrl+N`), type a title and Markdown; after ~1 s the status shows “Saved”.
   - Check `%APPDATA%\Hobonichi\workspace\notes\<uuid>.md` exists and contains the text; SQLite row in `.hobonichi\hobonichi.db` has matching title/hash.
   - Switch edit / split / preview; check headings, lists, tables, code blocks are sanitized and rendered.
   - Insert a fenced block with ` ```sql `, ` ```rust `, ` ```python `, ` ```javascript `, ` ```json `, ` ```bash ` and confirm highlighting.
   - `Ctrl+Z` / `Ctrl+Shift+Z` undo/redo; word count updates as you type.
6. **Folders & tags:** create, rename, delete a folder (notes move to parent); create a tag from the sidebar or the editor Tags popover, assign it, filter by tag.
7. **Pin / favorite / trash:** pin a note (stays on top), favorite it (Favorites view), move to trash, restore, delete permanently, empty trash.
8. **Search (FTS5):** type in the search box; results show highlighted excerpts. Try `-` and `"` to confirm no SQL/FTS errors.
9. **External change:** with the app open on a note, edit `notes\<uuid>.md` in another editor; reload the note (re-select it) → banner says the file changed on disk; then change it while the app has unsaved edits and try to save → conflict banner with **Load disk version** / **Overwrite with my edits**.
10. **Import / export:** import a `.md` file through the folder button → appears in the list; export a note and a list to a folder → files written with sanitized names.
11. **Global search (Phase 8A–8B):** `Ctrl+K` → federated FTS, entity toggles, advanced query tokens (`type:`, `tag:`, `after:`, etc.), saved searches. `Ctrl+Shift+P` → command palette (navigate, theme, reindex).
12. **Backup (Phase 9A):** Settings → Backup & recovery — full ZIP backup, verify, restore (restart required). `/recovery` for health check.
13. **Phase 1/2 regressions:** `get_foundation_status` still works (Dashboard collapsible + Settings), theme toggle, sidebar collapse, window restore, `Ctrl+1…7` navigation.

Set `RUST_LOG=hobonichi=debug` before `npm run tauri dev` for migration/workspace logs.

## Verify Phase 6A (checklist)

1. **Build:** `npm run build` and `cd src-tauri && cargo test` on Windows.
2. **Migration:** Settings or Dashboard foundation status lists `006_files`.
3. **Import managed:** Files → import one or more files as **managed** → copies appear under `workspace/attachments/`; source files on disk unchanged.
4. **Import referenced:** import as **referenced** → metadata only; trash/purge does not delete the original path.
5. **Duplicates:** import the same file twice with policy **skip**, **keep both**, and **link**.
6. **Archive date:** set archive date on import or in the detail panel; filter **Archive** in the sidebar.
7. **Folders / tags / trash:** create a collection, assign tags, favorite, move to trash, restore, purge (managed copy gone after purge).
8. **Search:** FTS finds display name / description; trash excluded from default views.
9. **Open / reveal:** opens the default app; reveal shows Explorer with the file selected.
10. **Optional links:** import `.md` or `.sql` with link checkboxes (creates note/SQL script + junction row when applicable).
11. **Regressions:** Notes, Tasks, SQL workspaces still load; `get_foundation_status` unchanged.

Preview pane and dashboard file counts are **Phase 6B**.

## Project layout

```text
docs/                 # Obsidian-friendly project docs
src/
  app/                # Shell components, router, stores (theme, ui, error)
  features/           # Feature modules; dashboard uses mock data
    notes/
      api/            # Typed invoke() wrappers
      components/     # Sidebar, list, editor pane, Markdown editor/preview, dialogs, context menu
      composables/    # usePanelWidth (resizable panels)
      stores/         # Pinia notesStore (draft, debounce, conflicts)
      utils/          # markdown render/count, error helpers
      views/          # NotesWorkspaceView
  shared/ui/          # Reusable Hi* components
  shared/             # navigation config, composables, types
  styles/             # Tailwind + design tokens
src-tauri/
  migrations/         # SQL migrations (embedded in Rust)
  src/
    core/             # Paths, errors (AppError → CommandError)
    db/               # SQLite + migration runner
    workspace/        # Bootstrap on startup (also syncs FTS index)
    features/notes/   # models, fs (atomic writes), repo (SQL/FTS), service (business rules)
    ipc/              # Tauri commands (system, notes)
  capabilities/       # Tauri 2 permissions (core, opener, window-state, dialog open/save)
```

## Git

Repository init is intentionally manual. `.gitignore` excludes `node_modules/`, `dist/`, `src-tauri/target/`, and `*.db`.

## License

Private / not yet specified.
