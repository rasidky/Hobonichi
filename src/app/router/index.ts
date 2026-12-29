import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";
import DashboardView from "@/features/dashboard/views/DashboardView.vue";
import FeaturePlaceholderView from "@/features/shared/views/FeaturePlaceholderView.vue";
import SettingsView from "@/features/settings/views/SettingsView.vue";
import NotesWorkspaceView from "@/features/notes/views/NotesWorkspaceView.vue";
import TasksWorkspaceView from "@/features/tasks/views/TasksWorkspaceView.vue";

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
    component: FeaturePlaceholderView,
    meta: { title: "SQL Scripts" },
    props: { featureName: "SQL Scripts", phaseLabel: "Phase 5" },
  },
  {
    path: "/files",
    name: "files",
    component: FeaturePlaceholderView,
    meta: { title: "Files" },
    props: { featureName: "Files", phaseLabel: "Phase 6" },
  },
  {
    path: "/calendar",
    name: "calendar",
    component: FeaturePlaceholderView,
    meta: { title: "Calendar" },
    props: { featureName: "Calendar", phaseLabel: "Phase 7" },
  },
  {
    path: "/journal",
    name: "journal",
    component: FeaturePlaceholderView,
    meta: { title: "Daily Journal" },
    props: { featureName: "Daily Journal", phaseLabel: "Phase 7" },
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
  ],
});