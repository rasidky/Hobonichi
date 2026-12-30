import { reactive, watch } from "vue";
import type { CalendarPrefs, CalendarViewMode } from "@/shared/types/calendar";

const KEY = "hobonichi.calendar.prefs";

function load(): CalendarPrefs {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { ...defaults(), ...JSON.parse(raw) };
  } catch {
    /* ignore */
  }
  return defaults();
}

function defaults(): CalendarPrefs {
  return { view: "month", firstDayOfWeek: 1, showTasks: true, locale: "id" };
}

const state = reactive<CalendarPrefs>(load());

watch(
  state,
  () => {
    localStorage.setItem(KEY, JSON.stringify({ ...state }));
  },
  { deep: true },
);

export function useCalendarPrefs() {
  function setView(view: CalendarViewMode) {
    state.view = view;
  }
  return { prefs: state, setView };
}