import type { Component } from "vue";
import {
  BookOpen,
  Calendar,
  Database,
  FolderOpen,
  LayoutDashboard,
  ListTodo,
  StickyNote,
} from "@lucide/vue";

export interface NavItem {
  name: string;
  path: string;
  title: string;
  icon: Component;
  /** Shown in UI; matches Ctrl+1…7 */
  shortcutIndex: number;
}

/** Primary sidebar routes (Settings is separate in the shell footer). */
export const PRIMARY_NAV: NavItem[] = [
  {
    name: "dashboard",
    path: "/",
    title: "Dashboard",
    icon: LayoutDashboard,
    shortcutIndex: 1,
  },
  {
    name: "notes",
    path: "/notes",
    title: "Notes",
    icon: StickyNote,
    shortcutIndex: 2,
  },
  {
    name: "tasks",
    path: "/tasks",
    title: "Tasks",
    icon: ListTodo,
    shortcutIndex: 3,
  },
  {
    name: "sql-scripts",
    path: "/sql-scripts",
    title: "SQL Scripts",
    icon: Database,
    shortcutIndex: 4,
  },
  {
    name: "files",
    path: "/files",
    title: "Files",
    icon: FolderOpen,
    shortcutIndex: 5,
  },
  {
    name: "calendar",
    path: "/calendar",
    title: "Calendar",
    icon: Calendar,
    shortcutIndex: 6,
  },
  {
    name: "journal",
    path: "/journal",
    title: "Daily Journal",
    icon: BookOpen,
    shortcutIndex: 7,
  },
];

export const SETTINGS_PATH = "/settings";