import type { CalendarOccurrence } from "@/shared/types/calendar";
import type { JournalEntrySummary } from "@/shared/types/journal";
import type { TaskSummary } from "@/shared/types/tasks";

export interface TodayWorkspaceSnapshot {
  localDate: string;
  events: CalendarOccurrence[];
  tasksToday: TaskSummary[];
  overdueTasks: TaskSummary[];
  journal?: JournalEntrySummary | null;
  completedTodayCount: number;
}

export interface Habit {
  id: string;
  name: string;
  color: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
  archivedAt?: string | null;
  completedToday: boolean;
}

export interface MoodEntry {
  entryDate: string;
  mood: number;
  note: string;
  updatedAt: string;
}

export interface ActivityTimelineItem {
  id: string;
  entityType: string;
  entityId: string;
  title: string;
  action: string;
  occurredAt: string;
}

export interface DashboardPlannerStats {
  habitsTotal: number;
  habitsDoneToday: number;
  moodToday?: MoodEntry | null;
  eventsNextSevenDays: number;
  recentActivity: ActivityTimelineItem[];
}

export interface ImportIcsResult {
  imported: number;
  failed: { title: string; message: string }[];
}

export interface ExportIcsResult {
  exported: number;
  path: string;
}

export interface EventReminderNotice {
  eventId: string;
  title: string;
  startAt: string;
}