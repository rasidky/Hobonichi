# Phase 6B report — File previews & polish

**Version:** 0.10.0  
**Date:** 2026-12-30

## Delivered

- In-app preview in Files workspace: images and PDF (base64 data URLs), plain text sources, messages for spreadsheets and unsupported types.
- IPC `files_preview` (8 MB cap for binary, 256 KB for text).
- Cross-links UI for notes, tasks, and SQL scripts; junction tables from migration `006_files.sql`.
- IPC `dashboard_file_stats` (storage summary, broken reference count, recent files, extension breakdown).
- Dashboard file library card.

## Verify

```bash
npm install
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

Manual:

1. Files — select a PNG/PDF/text file; confirm preview; pick a large file and see “too large” message.
2. Links — link a note, task, and SQL script; open from link chips; unlink one.
3. Dashboard — File library card shows counts, storage sizes, recent files; refresh works.
4. Broken reference — if you have a missing referenced file, broken count appears on dashboard.

## Next

Confirm on Windows, then approve Phase 7B or 8B.