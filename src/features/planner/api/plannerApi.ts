import { invoke } from "@tauri-apps/api/core";
import type { JournalEntryDetail } from "@/shared/types/journal";
import type {
  ActivityTimelineItem,
  DashboardPlannerStats,
  Habit,
  MoodEntry,
  TodayWorkspaceSnapshot,
} from "@/shared/types/planner";

export function todaySnapshot(localDate: string) {
  return invoke<TodayWorkspaceSnapshot>("planner_today_snapshot", { input: { localDate } });
}

export function listHabits(localDate: string) {
  return invoke<Habit[]>("planner_habits_list", { localDate });
}

export function createHabit(name: string, color?: string) {
  return invoke<Habit>("planner_habits_create", { input: { name, color } });
}

export function toggleHabitLog(habitId: string, logDate: string, completed: boolean) {
  return invoke<Habit[]>("planner_habits_toggle_log", {
    input: { habitId, logDate, completed },
  });
}

export function setMood(entryDate: string, mood: number, note?: string) {
  return invoke<MoodEntry>("planner_mood_set", { input: { entryDate, mood, note } });
}

export function getMood(entryDate: string) {
  return invoke<MoodEntry | null>("planner_mood_get", { entryDate });
}

export function activityTimeline(limit = 40) {
  return invoke<ActivityTimelineItem[]>("planner_activity_timeline", { input: { limit } });
}

export function createReviewJournal(kind: "weekly" | "monthly", entryDate: string) {
  return invoke<JournalEntryDetail>("planner_create_review_journal", {
    input: { kind, entryDate },
  });
}

export function dashboardPlannerStats(localDate: string) {
  return invoke<DashboardPlannerStats>("dashboard_planner_stats", { localDate });
}