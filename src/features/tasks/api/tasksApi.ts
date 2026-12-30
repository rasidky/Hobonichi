import { invoke } from "@tauri-apps/api/core";
import type {
  DashboardTaskStats,
  ListTasksInput,
  ProjectSummary,
  SubtaskSummary,
  TaskDetail,
  TaskReminderNotice,
  TaskSummary,
} from "@/shared/types/tasks";
import type { Tag } from "@/shared/types/notes";

export function localDateIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

export const tasksApi = {
  listProjects(includeArchived = false) {
    return invoke<ProjectSummary[]>("projects_list", { includeArchived });
  },
  createProject(input: {
    name: string;
    description?: string | null;
    color?: string | null;
    icon?: string | null;
  }) {
    return invoke<ProjectSummary>("projects_create", { input });
  },
  updateProject(input: {
    id: string;
    name: string;
    description: string;
    color: string;
    icon: string;
  }) {
    return invoke<ProjectSummary>("projects_update", { input });
  },
  archiveProject(id: string) {
    return invoke<void>("projects_archive", { id });
  },
  restoreProject(id: string) {
    return invoke<void>("projects_restore", { id });
  },
  deleteProject(id: string, moveTasksToInbox: boolean) {
    return invoke<void>("projects_delete", {
      input: { id, moveTasksToInbox },
    });
  },

  listTasks(input: ListTasksInput = {}) {
    return invoke<TaskSummary[]>("tasks_list", { input });
  },
  getTask(id: string) {
    return invoke<TaskDetail>("tasks_get", { id });
  },
  createTask(input: {
    title: string;
    description?: string | null;
    status?: string | null;
    priority?: number | null;
    projectId?: string | null;
    startAt?: string | null;
    dueAt?: string | null;
    parentId?: string | null;
    recurrenceRule?: string | null;
    reminderMinutes?: number | null;
    tagIds?: string[];
  }) {
    return invoke<TaskDetail>("tasks_create", { input });
  },
  updateTask(input: {
    id: string;
    title: string;
    description: string;
    status: string;
    priority: number;
    projectId?: string | null;
    startAt?: string | null;
    dueAt?: string | null;
    recurrenceRule?: string | null;
    reminderMinutes?: number | null;
  }) {
    return invoke<TaskDetail>("tasks_update", { input });
  },
  pollReminders(nowIso = new Date().toISOString()) {
    return invoke<TaskReminderNotice[]>("tasks_poll_reminders", {
      input: { nowIso },
    });
  },
  createSubtask(parentId: string, title: string) {
    return invoke<SubtaskSummary>("tasks_create_subtask", {
      input: { parentId, title },
    });
  },
  updateSubtask(input: {
    id: string;
    title?: string | null;
    status?: string | null;
    sortOrder?: number | null;
  }) {
    return invoke<SubtaskSummary>("tasks_update_subtask", { input });
  },
  reorderTasks(status: string, orderedIds: string[]) {
    return invoke<void>("tasks_reorder", {
      input: { status, orderedIds },
    });
  },
  duplicateTask(id: string) {
    return invoke<TaskDetail>("tasks_duplicate", { id });
  },
  trashTask(id: string) {
    return invoke<void>("tasks_trash", { id });
  },
  restoreTask(id: string) {
    return invoke<void>("tasks_restore", { id });
  },
  archiveTask(id: string) {
    return invoke<void>("tasks_archive", { id });
  },
  unarchiveTask(id: string) {
    return invoke<void>("tasks_unarchive", { id });
  },
  purgeTask(id: string) {
    return invoke<void>("tasks_purge", { id });
  },
  setTaskTags(taskId: string, tagIds: string[]) {
    return invoke<TaskDetail>("tasks_set_tags", {
      input: { taskId, tagIds },
    });
  },
  linkNote(taskId: string, noteId: string) {
    return invoke<TaskDetail>("tasks_link_note", {
      input: { taskId, noteId },
    });
  },
  unlinkNote(taskId: string, noteId: string) {
    return invoke<TaskDetail>("tasks_unlink_note", { taskId, noteId });
  },
  createNoteForTask(taskId: string) {
    return invoke<TaskDetail>("tasks_create_note", { taskId });
  },
  listTasksForNote(noteId: string) {
    return invoke<TaskSummary[]>("tasks_list_for_note", { noteId });
  },
  dashboardStats(clientLocalDate = localDateIso()) {
    return invoke<DashboardTaskStats>("dashboard_task_stats", { clientLocalDate });
  },

  listTags() {
    return invoke<Tag[]>("tags_list");
  },
  createTag(name: string, color?: string | null) {
    return invoke<Tag>("tags_create", { input: { name, color: color ?? null } });
  },
};