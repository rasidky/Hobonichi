import { invoke } from "@tauri-apps/api/core";
import type {
  CalendarCategory,
  CalendarEventDetail,
  CalendarRangeResult,
} from "@/shared/types/calendar";

export function listCategories() {
  return invoke<CalendarCategory[]>("calendar_categories_list");
}

export function createCategory(name: string, color: string) {
  return invoke<CalendarCategory>("calendar_categories_create", { name, color });
}

export function listRange(rangeStart: string, rangeEnd: string, includeCompletedTasks = false) {
  return invoke<CalendarRangeResult>("calendar_events_list_range", {
    input: { rangeStart, rangeEnd },
    includeCompletedTasks,
  });
}

export function getEvent(id: string) {
  return invoke<CalendarEventDetail>("calendar_events_get", { id });
}

export function createEvent(input: Record<string, unknown>) {
  return invoke<CalendarEventDetail>("calendar_events_create", { input });
}

export function updateEvent(input: Record<string, unknown>) {
  return invoke<CalendarEventDetail>("calendar_events_update", { input });
}

export function deleteEvent(id: string) {
  return invoke<void>("calendar_events_delete", { id });
}

export function duplicateEvent(id: string) {
  return invoke<CalendarEventDetail>("calendar_events_duplicate", { id });
}

export function rescheduleEvent(input: {
  occurrenceId: string;
  eventId: string;
  allDay: boolean;
  startAt: string;
  endAt: string;
}) {
  return invoke<CalendarEventDetail>("calendar_events_reschedule", { input });
}

export function rescheduleTask(input: { taskId: string; dueAt?: string; startAt?: string }) {
  return invoke<void>("calendar_tasks_reschedule", { input });
}

export function createTaskForDate(title: string, date: string, projectId?: string) {
  return invoke<void>("calendar_tasks_create_for_date", {
    input: { title, date, projectId },
  });
}

export function importIcs(path: string) {
  return invoke<{ imported: number; failed: { title: string; message: string }[] }>(
    "calendar_import_ics",
    { input: { path } },
  );
}

export function exportIcs(rangeStart: string, rangeEnd: string, destinationPath: string) {
  return invoke<{ exported: number; path: string }>("calendar_export_ics", {
    input: { rangeStart, rangeEnd, destinationPath },
  });
}

export function pollReminders(input: { clientNowIso: string; localDate: string }) {
  return invoke<{ eventId: string; title: string; startAt: string }[]>(
    "calendar_poll_reminders",
    { input },
  );
}