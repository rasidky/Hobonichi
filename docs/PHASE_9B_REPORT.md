---
tags: [hobonichi, phase-report]
---

# Phase 9B report — Backup automation

**Date:** 2026-12-30  
**App version:** 0.14.0  
**Status:** Ready for verification on Windows; awaiting approval before Phase 9C.

## Delivered

### Backend

- Migration `014_backup_automation.sql` — destinations, schedule (single `default` row), retention policy.
- `config_repo`, `scheduler`, `retention`, `integrity`, `portability` under `features/backup/`.
- `poll_scheduler` / `run_on_exit_backup` — all enabled destinations; retention after successful scheduled run.
- IPC: automation overview, destination CRUD, schedule/retention get+update, retention preview/apply, `backup_poll_scheduler`, `backup_run_on_exit`, `backup_integrity_report`, `portability_workspace_root_*`.
- `AppState.app_data_dir` for workspace root override file outside the workspace.

### Frontend

- Settings → **Backup automation** (`BackupAutomationPanel.vue`).
- `useScheduledBackups` in `AppLayout.vue` — startup poll, 5 min interval, optional non-blocking backup on close.

## Verify on Windows

```bash
npm install
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

### Smoke checklist

1. Add two backup destinations; enable schedule (e.g. daily) with at least one destination enabled.
2. **Poll now** or wait — confirm ZIP + `.meta.json` appear in each enabled destination.
3. Enable retention → **Preview** → **Apply** — confirm pinned and sole verified backup are not removed.
4. Run **Integrity report** — no unexpected `error` items on a healthy workspace.
5. Set a different workspace folder via portability UI → restart → app opens the new root (or reset override).
6. Re-run `cargo test full_backup_restore_roundtrip` (9A DR test still applies).

**Agent note:** `npm run build` and `cargo test` were not run in the Linux agent sandbox (no `node.exe` / `cargo`).

## Not in 9B (deferred)

- Selective restore, encryption, incremental backups (9C).
- True background scheduling when the app is quit.

## Exit criteria

- Build + tests pass locally.
- Scheduled backup + retention smoke test without data loss.
- User approval before starting 9C.