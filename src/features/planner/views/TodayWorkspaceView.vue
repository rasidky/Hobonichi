<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { Plus } from "@lucide/vue";
import * as plannerApi from "@/features/planner/api/plannerApi";
import { localDateString } from "@/features/calendar/utils/date";
import { formatRelativeTime } from "@/features/notes/utils/markdown";
import HiButton from "@/shared/ui/HiButton.vue";
import HiCard from "@/shared/ui/HiCard.vue";
import { useErrorStore } from "@/app/stores/error";
import type { ActivityTimelineItem, Habit, TodayWorkspaceSnapshot } from "@/shared/types/planner";

const router = useRouter();
const errorStore = useErrorStore();
const snap = ref<TodayWorkspaceSnapshot | null>(null);
const habits = ref<Habit[]>([]);
const timeline = ref<ActivityTimelineItem[]>([]);
const mood = ref<number | null>(null);
const newHabit = ref("");
const loading = ref(true);
const today = localDateString();

const moodLabels = ["", "Rough", "Low", "OK", "Good", "Great"];

async function reload() {
  loading.value = true;
  try {
    const [s, h, t, m] = await Promise.all([
      plannerApi.todaySnapshot(today),
      plannerApi.listHabits(today),
      plannerApi.activityTimeline(20),
      plannerApi.getMood(today),
    ]);
    snap.value = s;
    habits.value = h;
    timeline.value = t;
    mood.value = m?.mood ?? null;
  } catch (err) {
    errorStore.report(err, "Today");
  } finally {
    loading.value = false;
  }
}

onMounted(() => void reload());

async function toggleHabit(habit: Habit) {
  try {
    habits.value = await plannerApi.toggleHabitLog(habit.id, today, !habit.completedToday);
  } catch (err) {
    errorStore.report(err, "Habit");
  }
}

async function addHabit() {
  const name = newHabit.value.trim();
  if (!name) return;
  try {
    await plannerApi.createHabit(name);
    newHabit.value = "";
    habits.value = await plannerApi.listHabits(today);
  } catch (err) {
    errorStore.report(err, "Create habit");
  }
}

async function setMoodLevel(level: number) {
  try {
    const entry = await plannerApi.setMood(today, level);
    mood.value = entry.mood;
  } catch (err) {
    errorStore.report(err, "Mood");
  }
}

function openTimelineItem(item: ActivityTimelineItem) {
  const q = item.entityId;
  switch (item.entityType) {
    case "note":
      void router.push({ name: "notes", query: { note: q } });
      break;
    case "task":
      void router.push({ name: "tasks", query: { task: q } });
      break;
    case "journal":
      void router.push({ name: "journal", query: { date: q.length === 10 ? q : today } });
      break;
    case "event":
      void router.push({ name: "calendar", query: { event: q } });
      break;
    case "file":
      void router.push({ name: "files", query: { file: q } });
      break;
    default:
      break;
  }
}
</script>

<template>
  <div class="h-full overflow-auto bg-hi-paper p-4 dark:bg-zinc-950">
    <header class="mb-4 flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-hi-forest dark:text-hi-sage">Today</h1>
        <p class="text-hi-muted tabular-nums">{{ today }}</p>
      </div>
      <HiButton variant="ghost" @click="router.push({ name: 'dashboard' })">Dashboard</HiButton>
    </header>

    <p v-if="loading" class="text-hi-muted">Loading…</p>
    <div v-else class="grid gap-4 lg:grid-cols-2">
      <template v-if="snap">
        <HiCard title="Schedule" :description="`${snap.events.length} events`">
          <ul class="space-y-1 text-sm">
            <li v-for="ev in snap.events" :key="ev.occurrenceId">
              {{ ev.startAt.slice(11, 16) || "All day" }} — {{ ev.title }}
            </li>
            <li v-if="!snap.events.length" class="text-hi-muted">No events</li>
          </ul>
        </HiCard>
        <HiCard title="Tasks" :description="`${snap.tasksToday.length} due today`">
          <ul class="space-y-1 text-sm">
            <li v-for="t in snap.tasksToday" :key="t.id">{{ t.title }}</li>
          </ul>
          <p v-if="snap.overdueTasks.length" class="mt-2 text-sm text-hi-terracotta">
            {{ snap.overdueTasks.length }} overdue
          </p>
        </HiCard>
        <HiCard title="Journal" :description="snap.journal?.excerpt || 'Start writing'">
          <HiButton size="sm" @click="router.push({ name: 'journal' })">Open journal</HiButton>
        </HiCard>
        <HiCard title="Done today" :description="`${snap.completedTodayCount} tasks`">
          <p class="text-3xl font-semibold tabular-nums">{{ snap.completedTodayCount }}</p>
        </HiCard>
      </template>

      <HiCard title="Habits" :description="`${habits.filter((h) => h.completedToday).length} / ${habits.length} done`">
        <ul class="mb-2 space-y-1 text-sm">
          <li v-for="h in habits" :key="h.id" class="flex items-center gap-2">
            <input type="checkbox" :checked="h.completedToday" @change="toggleHabit(h)" />
            <span :style="{ color: h.color }" class="font-medium">{{ h.name }}</span>
          </li>
          <li v-if="!habits.length" class="text-hi-muted">No habits yet.</li>
        </ul>
        <form class="flex gap-1" @submit.prevent="addHabit">
          <input
            v-model="newHabit"
            type="text"
            placeholder="New habit"
            class="hi-input min-w-0 flex-1 text-sm"
          />
          <HiButton size="sm" type="submit"><Plus class="size-4" /></HiButton>
        </form>
      </HiCard>

      <HiCard title="Mood" :description="mood ? moodLabels[mood] : 'Not logged'">
        <div class="flex flex-wrap gap-2">
          <HiButton
            v-for="n in 5"
            :key="n"
            size="sm"
            :variant="mood === n ? 'primary' : 'secondary'"
            @click="setMoodLevel(n)"
          >
            {{ n }}
          </HiButton>
        </div>
        <p class="mt-2 text-xs text-hi-muted">{{ mood ? moodLabels[mood] : "Tap 1–5 for today" }}</p>
      </HiCard>

      <HiCard class="lg:col-span-2" title="Activity" description="Recent updates across your workspace">
        <ul class="divide-y divide-hi-border text-sm">
          <li
            v-for="item in timeline"
            :key="`${item.entityType}-${item.entityId}-${item.occurredAt}`"
            class="flex cursor-pointer justify-between gap-2 py-2 hover:bg-hi-paper/60"
            @click="openTimelineItem(item)"
          >
            <span class="truncate">
              <span class="text-xs uppercase text-hi-muted">{{ item.entityType }}</span>
              {{ item.title }}
            </span>
            <span class="shrink-0 text-xs text-hi-muted">{{ formatRelativeTime(item.occurredAt) }}</span>
          </li>
          <li v-if="!timeline.length" class="py-2 text-hi-muted">No recent activity.</li>
        </ul>
      </HiCard>
    </div>
  </div>
</template>