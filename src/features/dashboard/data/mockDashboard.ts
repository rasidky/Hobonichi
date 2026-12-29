/** Mock data for Phase 2 UI only — replaced by real queries in later phases. */

export interface MockTaskSummary {
  id: string;
  title: string;
  dueLabel: string;
  priority: "low" | "medium" | "high";
}

export interface MockRecentNote {
  id: string;
  title: string;
  editedLabel: string;
  folder: string;
}

export interface MockRecentSql {
  id: string;
  title: string;
  dialect: string;
  editedLabel: string;
}

export interface QuickAction {
  id: string;
  label: string;
  description: string;
  disabled: boolean;
}

export const MOCK_TASK_SUMMARY: MockTaskSummary[] = [
  {
    id: "t1",
    title: "Review migration 002 indexes",
    dueLabel: "Today",
    priority: "high",
  },
  {
    id: "t2",
    title: "Draft weekly journal template",
    dueLabel: "Tomorrow",
    priority: "medium",
  },
  {
    id: "t3",
    title: "Organize SQL snippets by dialect",
    dueLabel: "Fri",
    priority: "low",
  },
];

export const MOCK_RECENT_NOTES: MockRecentNote[] = [
  {
    id: "n1",
    title: "Meeting notes — project kickoff",
    editedLabel: "2 hours ago",
    folder: "Work",
  },
  {
    id: "n2",
    title: "Rust IPC patterns",
    editedLabel: "Yesterday",
    folder: "Dev",
  },
  {
    id: "n3",
    title: "Grocery list",
    editedLabel: "3 days ago",
    folder: "Personal",
  },
];

export const MOCK_RECENT_SQL: MockRecentSql[] = [
  {
    id: "s1",
    title: "List active tasks",
    dialect: "SQLite",
    editedLabel: "Yesterday",
  },
  {
    id: "s2",
    title: "Oracle — explain plan helper",
    dialect: "Oracle",
    editedLabel: "Last week",
  },
];

export const MOCK_QUICK_ACTIONS: QuickAction[] = [
  {
    id: "new-note",
    label: "New note",
    description: "Phase 3 — Notes CRUD",
    disabled: true,
  },
  {
    id: "new-task",
    label: "New task",
    description: "Phase 4 — Tasks",
    disabled: true,
  },
  {
    id: "new-sql",
    label: "New SQL script",
    description: "Phase 5 — SQL library",
    disabled: true,
  },
  {
    id: "search",
    label: "Global search",
    description: "Ctrl+K (placeholder)",
    disabled: false,
  },
];