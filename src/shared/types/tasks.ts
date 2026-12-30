import type { Tag } from "@/shared/types/notes";

export type TaskStatus = "todo" | "in_progress" | "done";

export type TaskView =
  | "inbox"
  | "today"
  | "upcoming"
  | "overdue"
  | "all"
  | "completed"
  | "archived"
  | "trash"
  | "project";

export type TaskSort = "manual" | "due" | "priority" | "updated" | "title";

export interface ProjectSummary {
  id: string;
  name: string;
  description: string;
  color: string;
  icon: string;
  sortOrder: number;
  archivedAt: string | null;
  deletedAt: string | null;
  createdAt: string;
  updatedAt: string;
  activeTaskCount: number;
  doneTaskCount: number;
}

export interface LinkedNoteSummary {
  id: string;
  title: string;
}

export interface SubtaskSummary {
  id: string;
  title: string;
  status: TaskStatus;
  sortOrder: number;
  completedAt: string | null;
}

export interface TaskSummary {
  id: string;
  title: string;
  status: TaskStatus;
  priority: number;
  projectId: string | null;
  startAt: string | null;
  dueAt: string | null;
  completedAt: string | null;
  parentId: string | null;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
  archivedAt: string | null;
  deletedAt: string | null;
  recurrenceRule: string | null;
  reminderMinutes: number | null;
  subtaskTotal: number;
  subtaskDone: number;
  tags: Tag[];
}

export interface TaskDetail {
  task: TaskSummary;
  description: string;
  subtasks: SubtaskSummary[];
  linkedNotes: LinkedNoteSummary[];
}

export interface ListTasksInput {
  view?: TaskView;
  projectId?: string | null;
  tagId?: string | null;
  query?: string | null;
  sort?: TaskSort;
  clientLocalDate?: string | null;
  status?: TaskStatus | null;
}

export interface TaskReminderNotice {
  id: string;
  title: string;
  dueAt: string;
}

export interface DashboardTaskStats {
  today: TaskSummary[];
  overdue: TaskSummary[];
  upcoming: TaskSummary[];
  completedTodayCount: number;
  projectProgress: { project: ProjectSummary; percentDone: number }[];
}

export const TASK_STATUSES: { value: TaskStatus; label: string }[] = [
  { value: "todo", label: "To Do" },
  { value: "in_progress", label: "In Progress" },
  { value: "done", label: "Done" },
];

export const TASK_PRIORITIES: { value: number; label: string }[] = [
  { value: 0, label: "None" },
  { value: 1, label: "Low" },
  { value: 2, label: "Medium" },
  { value: 3, label: "High" },
  { value: 4, label: "Urgent" },
];