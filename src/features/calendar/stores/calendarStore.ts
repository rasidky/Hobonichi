import { defineStore } from "pinia";
import { computed, ref } from "vue";
import * as api from "@/features/calendar/api/calendarApi";
import { addDays, localDateString, monthRange, weekRange } from "@/features/calendar/utils/date";
import { useCalendarPrefs } from "@/features/calendar/composables/useCalendarPrefs";
import { useErrorStore } from "@/app/stores/error";
import type {
  CalendarCategory,
  CalendarOccurrence,
  CalendarRangeResult,
  CalendarTaskOccurrence,
} from "@/shared/types/calendar";

export const useCalendarStore = defineStore("calendar", () => {
  const errorStore = useErrorStore();
  const { prefs } = useCalendarPrefs();

  const anchorDate = ref(localDateString());
  const categories = ref<CalendarCategory[]>([]);
  const range = ref<CalendarRangeResult>({ events: [], tasks: [] });
  const loading = ref(false);

  const events = computed(() => range.value.events);
  const tasks = computed(() => (prefs.showTasks ? range.value.tasks : []));

  async function loadCategories() {
    try {
      categories.value = await api.listCategories();
    } catch (err) {
      errorStore.report(err, "Calendar categories");
    }
  }

  function currentRange(): { start: string; end: string } {
    const a = anchorDate.value;
    if (prefs.view === "month") return monthRange(a);
    if (prefs.view === "week") return weekRange(a, prefs.firstDayOfWeek);
    if (prefs.view === "day") return { start: a, end: a };
    const end = addDays(a, 30);
    return { start: a, end };
  }

  async function reload() {
    loading.value = true;
    try {
      const { start, end } = currentRange();
      range.value = await api.listRange(start, end, false);
    } catch (err) {
      errorStore.report(err, "Calendar");
    } finally {
      loading.value = false;
    }
  }

  function goToday() {
    anchorDate.value = localDateString();
  }

  function shiftAnchor(delta: number) {
    if (prefs.view === "month") {
      const [y, m] = anchorDate.value.split("-").map(Number);
      const dt = new Date(y, m - 1 + delta, 1);
      anchorDate.value = localDateString(dt);
    } else {
      anchorDate.value = addDays(anchorDate.value, prefs.view === "week" ? delta * 7 : delta);
    }
  }

  function itemsForDate(date: string): { events: CalendarOccurrence[]; tasks: CalendarTaskOccurrence[] } {
    const dayEvents = events.value.filter((e) => {
      const s = e.startAt.slice(0, 10);
      const end = e.endAt.slice(0, 10);
      return date >= s && date <= end;
    });
    const dayTasks = tasks.value.filter((t) => t.at.slice(0, 10) === date);
    return { events: dayEvents, tasks: dayTasks };
  }

  return {
    prefs,
    anchorDate,
    categories,
    events,
    tasks,
    loading,
    loadCategories,
    reload,
    goToday,
    shiftAnchor,
    itemsForDate,
  };
});