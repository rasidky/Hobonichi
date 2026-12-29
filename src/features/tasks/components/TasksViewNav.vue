<script setup lang="ts">
import type { TaskView } from "@/shared/types/tasks";

defineProps<{
  active: TaskView;
  projectId: string | null;
}>();

const emit = defineEmits<{
  navigate: [TaskView, { projectId?: string | null }?];
}>();

const items: { view: TaskView; label: string }[] = [
  { view: "inbox", label: "Inbox" },
  { view: "today", label: "Today" },
  { view: "upcoming", label: "Upcoming" },
  { view: "overdue", label: "Overdue" },
  { view: "all", label: "All Tasks" },
  { view: "completed", label: "Completed" },
  { view: "archived", label: "Archived" },
  { view: "trash", label: "Trash" },
];
</script>

<template>
  <nav class="space-y-0.5 p-2 text-sm" aria-label="Task views">
    <button
      v-for="item in items"
      :key="item.view"
      type="button"
      class="flex w-full rounded-md px-3 py-2 text-left text-zinc-600 hover:bg-white/60 dark:text-zinc-400 dark:hover:bg-zinc-800/80"
      :class="active === item.view && item.view !== 'project' ? 'bg-white font-medium text-brand-forest dark:bg-zinc-800 dark:text-brand-matcha' : ''"
      @click="emit('navigate', item.view)"
    >
      {{ item.label }}
    </button>
  </nav>
</template>