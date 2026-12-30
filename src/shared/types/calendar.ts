export interface CalendarCategory {
  id: string;
  name: string;
  color: string;
  sortOrder: number;
}

export interface CalendarOccurrence {
  occurrenceId: string;
  eventId: string;
  title: string;
  categoryId?: string | null;
  categoryColor?: string | null;
  projectId?: string | null;
  allDay: boolean;
  startAt: string;
  endAt: string;
  timezone: string;
  location: string;
  isRecurringInstance: boolean;
}

export interface EventReminder {
  id: string;
  minutesBefore: number;
}

export interface CalendarEventDetail {
  event: {
    id: string;
    title: string;
    categoryId?: string | null;
    projectId?: string | null;
    allDay: boolean;
    startAt: string;
    endAt: string;
    timezone: string;
    location: string;
    hasRecurrence: boolean;
  };
  description: string;
  recurrenceRule?: string | null;
  recurrenceParentId?: string | null;
  reminders: EventReminder[];
  createdAt: string;
  updatedAt: string;
}

export interface CalendarTaskOccurrence {
  taskId: string;
  title: string;
  kind: string;
  at: string;
  allDay: boolean;
  status: string;
  priority: number;
  projectId?: string | null;
}

export interface CalendarRangeResult {
  events: CalendarOccurrence[];
  tasks: CalendarTaskOccurrence[];
}

export type CalendarViewMode = "month" | "week" | "day" | "agenda";

export interface CalendarPrefs {
  view: CalendarViewMode;
  firstDayOfWeek: 0 | 1;
  showTasks: boolean;
  locale: "id" | "en";
}