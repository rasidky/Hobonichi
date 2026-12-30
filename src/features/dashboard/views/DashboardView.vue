<script setup lang="ts">
import { ChevronDown, ChevronRight, RefreshCw } from "@lucide/vue";
import { computed, ref } from "vue";
import { RouterLink } from "vue-router";
import { useUiStore } from "@/app/stores/ui";
import { useFoundationStatus } from "@/shared/composables/useFoundationStatus";
import { useDashboardTaskStats } from "@/features/dashboard/composables/useDashboardTaskStats";
import { MOCK_QUICK_ACTIONS, MOCK_RECENT_NOTES } from "@/features/dashboard/data/mockDashboard";
import { useDashboardSqlStats } from "@/features/dashboard/composables/useDashboardSqlStats";
import { useDashboardFileStats } from "@/features/dashboard/composables/useDashboardFileStats";
import { useDashboardPlannerStats } from "@/features/dashboard/composables/useDashboardPlannerStats";
import { formatBytes } from "@/features/files/utils/format";
import { formatDue } from "@/features/tasks/utils/taskFormat";
import { formatRelativeTime } from "@/features/notes/utils/markdown";
import HiCard from "@/shared/ui/HiCard.vue";
import HiButton from "@/shared/ui/HiButton.vue";

const ui = useUiStore();
const foundationOpen = ref(false);
const { status, loading, loadStatus } = useFoundationStatus({ loadOnMount: true });
const { stats, loading: tasksLoading, reload: reloadTasks } = useDashboardTaskStats();
const { stats: sqlStats, loading: sqlLoading, reload: reloadSql } = useDashboardSqlStats();
const { stats: fileStats, loading: fileLoading, reload: reloadFiles } = useDashboardFileStats();
const { stats: plannerStats, loading: plannerLoading, reload: reloadPlanner } = useDashboardPlannerStats();

const todayPreview = computed(() => stats.value?.today.slice(0, 3) ?? []);

function onQuickAction(id: string) {
  if (id === "search") ui.openSearch();
}
</script>

<template>
  <div class="mx-auto max-w-5xl space-y-6 p-6">
    <header class="flex flex-wrap items-end justify-between gap-2">
      <div>
        <h2 class="text-lg font-semibold tracking-tight text-brand-forest dark:text-brand-matcha">
          Your Daily Workspace
        </h2>
        <p class="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
          Task summaries load from SQLite. Open the Today workspace for calendar, journal, and tasks in one place.
        </p>
      </div>
      <RouterLink
        to="/today"
        class="rounded-lg border border-brand-sage/40 bg-brand-paper px-3 py-1.5 text-sm font-medium text-brand-forest hover:bg-brand-matcha/30 dark:border-zinc-700 dark:bg-zinc-900 dark:text-brand-matcha"
      >
        Today workspace
      </RouterLink>
    </header>

    <div class="flex items-center justify-between gap-2">
      <h3 class="text-sm font-medium text-zinc-800 dark:text-zinc-100">Tasks</h3>
      <HiButton variant="ghost" size="sm" :loading="tasksLoading" @click="reloadTasks()">
        <RefreshCw class="size-3.5" />
        Refresh
      </HiButton>
    </div>

    <div v-if="stats" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <HiCard title="Today" :description="`${stats.today.length} open`">
        <ul class="space-y-2 text-sm">
          <li v-for="task in todayPreview" :key="task.id" class="truncate">{{ task.title }}</li>
          <li v-if="stats.today.length === 0" class="text-zinc-500">Nothing scheduled for today.</li>
        </ul>
        <RouterLink class="mt-3 inline-block text-xs text-brand-sage hover:underline" to="/tasks">Open Tasks</RouterLink>
      </HiCard>
      <HiCard title="Overdue" :description="`${stats.overdue.length} tasks`">
        <ul class="space-y-1 text-sm">
          <li v-for="task in stats.overdue.slice(0, 3)" :key="task.id" class="truncate text-red-700 dark:text-red-400">
            {{ task.title }}
          </li>
          <li v-if="stats.overdue.length === 0" class="text-zinc-500">You're caught up.</li>
        </ul>
      </HiCard>
      <HiCard title="Upcoming" :description="`${stats.upcoming.length} scheduled`">
        <ul class="space-y-1 text-sm">
          <li v-for="task in stats.upcoming.slice(0, 3)" :key="task.id">
            <span class="truncate">{{ task.title }}</span>
            <span class="ml-1 text-xs text-zinc-500">{{ formatDue(task.dueAt) }}</span>
          </li>
        </ul>
      </HiCard>
      <HiCard title="Completed today" :description="`${stats.completedTodayCount} done`">
        <p class="text-2xl font-semibold tabular-nums text-brand-forest dark:text-brand-matcha">
          {{ stats.completedTodayCount }}
        </p>
      </HiCard>
    </div>

    <HiCard v-if="stats && stats.projectProgress.length > 0" title="Project progress">
      <ul class="space-y-3">
        <li v-for="row in stats.projectProgress" :key="row.project.id">
          <div class="flex justify-between text-sm">
            <span>{{ row.project.name }}</span>
            <span class="text-zinc-500">{{ row.percentDone }}%</span>
          </div>
          <div class="mt-1 h-1.5 rounded-full bg-zinc-200 dark:bg-zinc-800">
            <div
              class="h-1.5 rounded-full bg-brand-sage"
              :style="{ width: `${row.percentDone}%` }"
            />
          </div>
        </li>
      </ul>
    </HiCard>

    <section class="space-y-3">
      <div class="flex items-center justify-between gap-2">
        <h3 class="text-sm font-medium text-zinc-800 dark:text-zinc-100">Planner</h3>
        <HiButton variant="ghost" size="sm" :loading="plannerLoading" @click="reloadPlanner()">
          <RefreshCw class="size-3.5" />
          Refresh
        </HiButton>
      </div>
      <div v-if="plannerStats" class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <HiCard title="Habits today" :description="`${plannerStats.habitsDoneToday} / ${plannerStats.habitsTotal} done`">
          <p class="text-2xl font-semibold tabular-nums text-brand-forest dark:text-brand-matcha">
            {{ plannerStats.habitsTotal ? Math.round((plannerStats.habitsDoneToday / plannerStats.habitsTotal) * 100) : 0 }}%
          </p>
          <RouterLink class="mt-3 inline-block text-xs text-brand-sage hover:underline" to="/today">Open Today</RouterLink>
        </HiCard>
        <HiCard title="Mood" :description="plannerStats.moodToday ? `Logged · ${plannerStats.moodToday.mood}/5` : 'Not logged yet'">
          <p class="text-2xl font-semibold tabular-nums">
            {{ plannerStats.moodToday?.mood ?? "—" }}
          </p>
        </HiCard>
        <HiCard title="Events (7 days)" :description="`${plannerStats.eventsNextSevenDays} upcoming`">
          <p class="text-2xl font-semibold tabular-nums">{{ plannerStats.eventsNextSevenDays }}</p>
          <RouterLink class="mt-3 inline-block text-xs text-brand-sage hover:underline" to="/calendar">Open Calendar</RouterLink>
        </HiCard>
        <HiCard title="Recent activity" description="Latest workspace updates">
          <ul class="space-y-1 text-sm">
            <li v-for="item in plannerStats.recentActivity.slice(0, 4)" :key="item.id" class="truncate">
              <span class="text-zinc-500">{{ item.entityType }}</span> {{ item.title }}
            </li>
            <li v-if="plannerStats.recentActivity.length === 0" class="text-zinc-500">No activity yet.</li>
          </ul>
        </HiCard>
      </div>
    </section>

    <div class="grid gap-6 lg:grid-cols-2">
      <HiCard title="Recent notes" description="Mock data">
        <ul class="divide-y divide-zinc-100 dark:divide-zinc-800">
          <li
            v-for="note in MOCK_RECENT_NOTES"
            :key="note.id"
            class="flex justify-between gap-2 py-2 text-sm"
          >
            <span class="truncate font-medium">{{ note.title }}</span>
            <span class="shrink-0 text-xs text-zinc-500">{{ note.editedLabel }}</span>
          </li>
        </ul>
      </HiCard>

      <HiCard
        title="SQL scripts"
        :description="
          sqlStats
            ? `${sqlStats.totalActive} active · ${sqlStats.favorites} favorites · ${sqlStats.archived} archived`
            : 'Loading…'
        "
      >
        <div class="mb-2 flex justify-end">
          <HiButton variant="ghost" size="sm" :loading="sqlLoading" @click="reloadSql()">
            <RefreshCw class="size-3.5" />
          </HiButton>
        </div>
        <ul v-if="sqlStats" class="divide-y divide-zinc-100 dark:divide-zinc-800">
          <li
            v-for="sql in sqlStats.recent"
            :key="sql.id"
            class="flex justify-between gap-2 py-2 text-sm"
          >
            <span class="truncate">
              <span class="font-medium">{{ sql.title }}</span>
              <span class="ml-2 text-xs text-zinc-500">{{ sql.dialect }}</span>
            </span>
            <span class="shrink-0 text-xs text-zinc-500">
              {{ formatRelativeTime(sql.updatedAt) }}
            </span>
          </li>
          <li v-if="sqlStats.recent.length === 0" class="py-2 text-sm text-zinc-500">
            No scripts yet.
          </li>
        </ul>
        <RouterLink class="mt-3 inline-block text-xs text-brand-sage hover:underline" to="/sql">
          Open SQL workspace
        </RouterLink>
      </HiCard>

      <HiCard
        title="File library"
        :description="
          fileStats
            ? `${fileStats.totalActive} active · ${formatBytes(fileStats.managedBytesTotal)} managed · ${formatBytes(fileStats.attachmentsDirBytes)} on disk`
            : 'Loading…'
        "
      >
        <div class="mb-2 flex justify-end">
          <HiButton variant="ghost" size="sm" :loading="fileLoading" @click="reloadFiles()">
            <RefreshCw class="size-3.5" />
          </HiButton>
        </div>
        <template v-if="fileStats">
          <p v-if="fileStats.brokenRefs > 0" class="mb-2 text-xs text-amber-700 dark:text-amber-300">
            {{ fileStats.brokenRefs }} broken external reference{{ fileStats.brokenRefs === 1 ? '' : 's' }}.
          </p>
          <ul class="divide-y divide-zinc-100 dark:divide-zinc-800">
            <li
              v-for="file in fileStats.recent"
              :key="file.id"
              class="flex justify-between gap-2 py-2 text-sm"
            >
              <span class="truncate font-medium">{{ file.displayName }}</span>
              <span class="shrink-0 text-xs text-zinc-500">
                {{ formatRelativeTime(file.updatedAt) }}
              </span>
            </li>
            <li v-if="fileStats.recent.length === 0" class="py-2 text-sm text-zinc-500">No files yet.</li>
          </ul>
          <p v-if="fileStats.extensionCounts.length" class="mt-3 text-xs text-zinc-500">
            Top types:
            <span v-for="(row, i) in fileStats.extensionCounts" :key="row.extension">
              {{ row.extension }} ({{ row.count }})<span v-if="i < fileStats.extensionCounts.length - 1"> · </span>
            </span>
          </p>
        </template>
        <RouterLink class="mt-3 inline-block text-xs text-brand-sage hover:underline" to="/files">
          Open Files
        </RouterLink>
      </HiCard>
    </div>

    <HiCard title="Quick actions">
      <div class="flex flex-wrap gap-2">
        <HiButton
          v-for="action in MOCK_QUICK_ACTIONS"
          :key="action.id"
          variant="secondary"
          size="sm"
          :disabled="action.disabled"
          :title="action.description"
          @click="onQuickAction(action.id)"
        >
          {{ action.label }}
        </HiButton>
        <RouterLink to="/tasks">
          <HiButton variant="secondary" size="sm">Open Tasks</HiButton>
        </RouterLink>
      </div>
    </HiCard>

    <section class="rounded-lg border border-zinc-200 dark:border-zinc-800">
      <button
        type="button"
        class="flex w-full items-center gap-2 px-4 py-3 text-left text-sm font-medium text-zinc-700 dark:text-zinc-300"
        @click="foundationOpen = !foundationOpen"
      >
        <ChevronDown v-if="foundationOpen" class="size-4" />
        <ChevronRight v-else class="size-4" />
        Phase 1 foundation status
      </button>
      <div v-show="foundationOpen" class="border-t border-zinc-200 px-4 py-3 dark:border-zinc-800">
        <HiButton variant="secondary" size="sm" :loading="loading" @click="loadStatus()">
          <RefreshCw class="size-3.5" />
          Refresh
        </HiButton>
        <pre
          v-if="status"
          class="mt-3 max-h-64 overflow-auto rounded-md border border-zinc-200 bg-zinc-50 p-3 text-xs text-zinc-700 dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-300"
        >{{ JSON.stringify(status, null, 2) }}</pre>
      </div>
    </section>
  </div>
</template>