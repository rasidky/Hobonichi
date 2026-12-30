# Phase 4B report — Recurring tasks & reminders

**Version:** 0.8.0  
**Date:** 2026-12-30

## Delivered

- SQLite migration `009_tasks_recurring` on `tasks`.
- Recurrence uses the same JSON shape as calendar (`freq`, `interval`, `byWeekday`, `until`).
- Completing a recurring parent task rolls `due_at` forward and resets status to `todo`; kanban drop to Done uses the same logic.
- Reminder metadata with per-due dedupe via `reminder_fired_for_due`.
- IPC `tasks_poll_reminders`; frontend poll every 60s with `@tauri-apps/plugin-notification`.

## Verify

```bash
npm install
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

Manual:

1. Create a task with due date, daily repeat, and a 15-minute reminder. Save.
2. Allow notifications when prompted.
3. Set system clock or use a due time a few minutes ahead — expect one OS notification per due occurrence.
4. Mark the task Done — due advances, status returns to To Do, reminder can fire again for the new due.

## Next

Confirm on Windows, then approve Phase 5B, 6B, 7B, or 8B.