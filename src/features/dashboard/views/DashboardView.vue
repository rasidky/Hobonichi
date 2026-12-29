<script setup lang="ts">
import { ChevronDown, ChevronRight, RefreshCw } from "@lucide/vue";
import { ref } from "vue";
import { useUiStore } from "@/app/stores/ui";
import { useFoundationStatus } from "@/shared/composables/useFoundationStatus";
import {
  MOCK_QUICK_ACTIONS,
  MOCK_RECENT_NOTES,
  MOCK_RECENT_SQL,
  MOCK_TASK_SUMMARY,
} from "@/features/dashboard/data/mockDashboard";
import HiCard from "@/shared/ui/HiCard.vue";
import HiButton from "@/shared/ui/HiButton.vue";

const ui = useUiStore();
const foundationOpen = ref(false);
const { status, loading, loadStatus } = useFoundationStatus({ loadOnMount: true });

function priorityClass(priority: string) {
  if (priority === "high") return "text-red-600 dark:text-red-400";
  if (priority === "medium") return "text-amber-600 dark:text-amber-400";
  return "text-zinc-500";
}

function onQuickAction(id: string) {
  if (id === "search") ui.openSearch();
}
</script>

<template>
  <div class="mx-auto max-w-5xl space-y-6 p-6">
    <header>
      <h2 class="text-lg font-semibold tracking-tight text-zinc-900 dark:text-zinc-50">
        Good day
      </h2>
      <p class="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
        Overview uses mock data until Phase 3+. Foundation IPC from Phase 1 remains available below.
      </p>
    </header>

    <h3 class="sr-only">Task summary</h3>
    <div class="grid gap-3 sm:grid-cols-3">
      <HiCard v-for="task in MOCK_TASK_SUMMARY" :key="task.id">
        <p class="text-sm font-medium text-zinc-800 dark:text-zinc-100">{{ task.title }}</p>
        <p class="mt-2 flex justify-between text-xs">
          <span class="text-zinc-500">Due {{ task.dueLabel }}</span>
          <span :class="priorityClass(task.priority)">{{ task.priority }}</span>
        </p>
      </HiCard>
    </div>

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

        <HiCard title="Recent SQL scripts" description="Mock data">
          <ul class="divide-y divide-zinc-100 dark:divide-zinc-800">
            <li
              v-for="sql in MOCK_RECENT_SQL"
              :key="sql.id"
              class="flex justify-between gap-2 py-2 text-sm"
            >
              <span class="truncate">
                <span class="font-medium">{{ sql.title }}</span>
                <span class="ml-2 text-xs text-zinc-500">{{ sql.dialect }}</span>
              </span>
              <span class="shrink-0 text-xs text-zinc-500">{{ sql.editedLabel }}</span>
            </li>
          </ul>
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