<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { open, save } from "@tauri-apps/plugin-dialog";
import { CalendarPlus, ChevronLeft, ChevronRight, Download, Upload } from "@lucide/vue";
import { useCalendarStore } from "@/features/calendar/stores/calendarStore";
import { useCalendarPrefs } from "@/features/calendar/composables/useCalendarPrefs";
import * as api from "@/features/calendar/api/calendarApi";
import { addDays, localDateString, monthRange, weekRange } from "@/features/calendar/utils/date";
import EventEditorDialog from "@/features/calendar/components/EventEditorDialog.vue";
import HiButton from "@/shared/ui/HiButton.vue";
import { useErrorStore } from "@/app/stores/error";

const store = useCalendarStore();
const { prefs, setView } = useCalendarPrefs();
const router = useRouter();
const route = useRoute();
const errorStore = useErrorStore();

const editorOpen = ref(false);
const editorSeed = ref<{ startAt: string; endAt: string }>({
  startAt: localDateString(),
  endAt: localDateString(),
});

const titleLabel = computed(() => {
  const d = store.anchorDate;
  if (prefs.view === "month") return d.slice(0, 7);
  return d;
});

const gridDays = computed(() => {
  const { start, end } =
    prefs.view === "month"
      ? monthRange(store.anchorDate)
      : prefs.view === "week"
        ? weekRange(store.anchorDate, prefs.firstDayOfWeek)
        : { start: store.anchorDate, end: store.anchorDate };
  const days: string[] = [];
  let cur = start;
  while (cur <= end) {
    days.push(cur);
    cur = addDays(cur, 1);
  }
  return days;
});

onMounted(async () => {
  await store.loadCategories();
  const eventId = route.query.event;
  if (typeof eventId === "string") {
    try {
      const detail = await api.getEvent(eventId);
      store.anchorDate = detail.event.startAt.slice(0, 10);
    } catch (err) {
      errorStore.report(err, "Open calendar event");
    }
  }
  await store.reload();
});

watch(
  () => [store.anchorDate, prefs.view, prefs.showTasks],
  () => void store.reload(),
);

function openCreate(date: string) {
  editorSeed.value = { startAt: date, endAt: date };
  editorOpen.value = true;
}

async function saveEvent(payload: {
  title: string;
  description: string;
  categoryId?: string;
  allDay: boolean;
  startAt: string;
  endAt: string;
  location: string;
  reminderMinutes?: number[];
}) {
  try {
    await api.createEvent({
      title: payload.title,
      description: payload.description,
      categoryId: payload.categoryId,
      allDay: payload.allDay,
      startAt: payload.startAt,
      endAt: payload.endAt,
      location: payload.location,
      timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
      reminderMinutes: payload.reminderMinutes,
    });
    await store.reload();
  } catch (err) {
    errorStore.report(err, "Create event");
  }
}

function openTask(taskId: string) {
  void router.push({ name: "tasks", query: { task: taskId } });
}

async function importIcsFile() {
  const picked = await open({
    multiple: false,
    filters: [{ name: "iCalendar", extensions: ["ics"] }],
  });
  if (!picked || Array.isArray(picked)) return;
  try {
    const result = await api.importIcs(picked);
    await store.reload();
    if (result.failed.length) {
      errorStore.report(new Error(`${result.failed.length} events failed to import`), "ICS import");
    }
  } catch (err) {
    errorStore.report(err, "ICS import");
  }
}

async function exportIcsFile() {
  const { start, end } =
    prefs.view === "month"
      ? monthRange(store.anchorDate)
      : prefs.view === "week"
        ? weekRange(store.anchorDate, prefs.firstDayOfWeek)
        : { start: store.anchorDate, end: store.anchorDate };
  const path = await save({
    defaultPath: `hobonichi-${start}.ics`,
    filters: [{ name: "iCalendar", extensions: ["ics"] }],
  });
  if (!path) return;
  try {
    await api.exportIcs(start, end, path);
  } catch (err) {
    errorStore.report(err, "ICS export");
  }
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col bg-hi-paper text-hi-ink dark:bg-zinc-950 dark:text-zinc-100">
    <header class="flex flex-wrap items-center gap-2 border-b border-hi-border px-4 py-3">
      <div class="flex items-center gap-1">
        <HiButton variant="ghost" size="sm" @click="store.shiftAnchor(-1)">
          <ChevronLeft class="size-4" />
        </HiButton>
        <HiButton variant="ghost" size="sm" @click="store.goToday">Today</HiButton>
        <HiButton variant="ghost" size="sm" @click="store.shiftAnchor(1)">
          <ChevronRight class="size-4" />
        </HiButton>
        <span class="ml-2 text-lg font-semibold tabular-nums">{{ titleLabel }}</span>
      </div>
      <div class="ml-auto flex flex-wrap items-center gap-2">
        <div class="flex rounded-lg border border-hi-border p-0.5 text-sm">
          <button
            v-for="v in ['month', 'week', 'day', 'agenda']"
            :key="v"
            class="rounded-md px-2 py-1 capitalize"
            :class="prefs.view === v ? 'bg-hi-forest text-white' : 'text-hi-muted'"
            @click="setView(v as typeof prefs.view)"
          >
            {{ v }}
          </button>
        </div>
        <label class="flex items-center gap-1 text-sm text-hi-muted">
          <input v-model="prefs.showTasks" type="checkbox" />
          Tasks
        </label>
        <HiButton size="sm" variant="secondary" title="Import ICS" @click="importIcsFile">
          <Upload class="size-4" />
        </HiButton>
        <HiButton size="sm" variant="secondary" title="Export ICS" @click="exportIcsFile">
          <Download class="size-4" />
        </HiButton>
        <HiButton size="sm" @click="openCreate(store.anchorDate)">
          <CalendarPlus class="size-4" />
          Event
        </HiButton>
      </div>
    </header>

    <div v-if="store.loading" class="p-6 text-hi-muted">Loading…</div>

    <div v-else-if="prefs.view === 'agenda'" class="min-h-0 flex-1 overflow-auto p-4">
      <div v-for="day in gridDays" :key="day" class="mb-4">
        <div class="text-sm font-semibold text-hi-forest dark:text-hi-sage">{{ day }}</div>
        <ul class="mt-1 space-y-1">
          <li
            v-for="ev in store.itemsForDate(day).events"
            :key="ev.occurrenceId"
            class="rounded-md border border-hi-border px-2 py-1 text-sm"
            :style="{ borderLeftColor: ev.categoryColor ?? '#819477', borderLeftWidth: '3px' }"
          >
            {{ ev.title }}
          </li>
          <li
            v-for="tk in store.itemsForDate(day).tasks"
            :key="tk.taskId + tk.kind"
            class="cursor-pointer rounded-md bg-hi-matcha/40 px-2 py-1 text-sm dark:bg-zinc-800"
            @click="openTask(tk.taskId)"
          >
            ☐ {{ tk.title }} <span class="text-hi-muted">({{ tk.kind }})</span>
          </li>
        </ul>
      </div>
    </div>

    <div
      v-else
      class="grid min-h-0 flex-1 auto-rows-fr gap-px bg-hi-border p-px"
      :class="prefs.view === 'day' ? 'grid-cols-1' : 'grid-cols-7'"
    >
      <div
        v-for="day in gridDays"
        :key="day"
        class="flex min-h-24 flex-col bg-hi-paper p-1 dark:bg-zinc-950"
        :class="day.slice(0, 7) !== store.anchorDate.slice(0, 7) && prefs.view === 'month' ? 'opacity-50' : ''"
        @dblclick="openCreate(day)"
      >
        <div class="text-xs font-medium tabular-nums" :class="day === localDateString() ? 'text-hi-terracotta' : ''">
          {{ day.slice(8) }}
        </div>
        <button
          v-for="ev in store.itemsForDate(day).events.slice(0, 3)"
          :key="ev.occurrenceId"
          class="mt-0.5 truncate rounded px-1 text-left text-[11px] text-white"
          :style="{ background: ev.categoryColor ?? '#819477' }"
        >
          {{ ev.title }}
        </button>
        <button
          v-for="tk in store.itemsForDate(day).tasks.slice(0, 2)"
          :key="tk.taskId + tk.kind"
          class="mt-0.5 truncate rounded bg-hi-matcha/60 px-1 text-left text-[11px] dark:bg-zinc-800"
          @click="openTask(tk.taskId)"
        >
          {{ tk.title }}
        </button>
      </div>
    </div>

    <EventEditorDialog
      v-model:open="editorOpen"
      :categories="store.categories"
      :initial="{
        startAt: editorSeed.startAt,
        endAt: editorSeed.endAt,
        allDay: true,
      }"
      @save="saveEvent"
    />
  </div>
</template>