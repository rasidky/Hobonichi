import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";
import DashboardView from "@/features/dashboard/views/DashboardView.vue";
import SettingsView from "@/features/settings/views/SettingsView.vue";
import RecoveryWorkspaceView from "@/features/settings/views/RecoveryWorkspaceView.vue";
import NotesWorkspaceView from "@/features/notes/views/NotesWorkspaceView.vue";
import TasksWorkspaceView from "@/features/tasks/views/TasksWorkspaceView.vue";
import SqlWorkspaceView from "@/features/sql/views/SqlWorkspaceView.vue";
import FilesWorkspaceView from "@/features/files/views/FilesWorkspaceView.vue";
import CalendarWorkspaceView from "@/features/calendar/views/CalendarWorkspaceView.vue";
import JournalWorkspaceView from "@/features/journal/views/JournalWorkspaceView.vue";
import TodayWorkspaceView from "@/features/planner/views/TodayWorkspaceView.vue";

const placeholderRoutes: RouteRecordRaw[] = [
  {
    path: "/notes",
    name: "notes",
    component: NotesWorkspaceView,
    meta: { title: "Notes" },
  },
  {
    path: "/tasks",
    name: "tasks",
    component: TasksWorkspaceView,
    meta: { title: "Tasks" },
  },
  {
    path: "/sql-scripts",
    name: "sql-scripts",
    component: SqlWorkspaceView,
    meta: { title: "SQL Scripts" },
  },
  {
    path: "/files",
    name: "files",
    component: FilesWorkspaceView,
    meta: { title: "Files" },
  },
  {
    path: "/calendar",
    name: "calendar",
    component: CalendarWorkspaceView,
    meta: { title: "Calendar" },
  },
  {
    path: "/journal",
    name: "journal",
    component: JournalWorkspaceView,
    meta: { title: "Daily Journal" },
  },
  {
    path: "/today",
    name: "today",
    component: TodayWorkspaceView,
    meta: { title: "Today" },
  },
];

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      name: "dashboard",
      component: DashboardView,
      meta: { title: "Dashboard" },
    },
    ...placeholderRoutes,
    {
      path: "/settings",
      name: "settings",
      component: SettingsView,
      meta: { title: "Settings" },
    },
    {
      path: "/recovery",
      name: "recovery",
      component: RecoveryWorkspaceView,
      meta: { title: "Recovery" },
    },
  ],
});