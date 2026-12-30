<script setup lang="ts">
import { Bell, Repeat } from "@lucide/vue";
import type { TaskSummary } from "@/shared/types/tasks";
import { formatDue, priorityClass, priorityLabel, statusLabel } from "@/features/tasks/utils/taskFormat";

defineProps<{
  tasks: TaskSummary[];
  selectedId: string | null;
}>();

const emit = defineEmits<{
  select: [string];
  contextmenu: [taskId: string, event: MouseEvent];
}>();
</script>

<template>
  <ul class="divide-y divide-zinc-200/80 dark:divide-zinc-800">
    <li v-if="tasks.length === 0" class="px-4 py-8 text-center text-sm text-zinc-500">No tasks here.</li>
    <li
      v-for="task in tasks"
      :key="task.id"
      class="flex cursor-pointer items-center gap-3 px-4 py-3 transition hover:bg-white/80 dark:hover:bg-zinc-900/60"
      :class="task.id === selectedId ? 'bg-white dark:bg-zinc-900' : ''"
      @click="emit('select', task.id)"
      @contextmenu.prevent="emit('contextmenu', task.id, $event)"
    >
      <span class="w-24 shrink-0 text-xs text-zinc-500">{{ statusLabel(task.status) }}</span>
      <span class="flex min-w-0 flex-1 items-center gap-1.5 truncate text-sm font-medium">
        <Repeat v-if="task.recurrenceRule" class="size-3 shrink-0 text-brand-sage" title="Recurring" />
        <Bell
          v-if="task.reminderMinutes != null"
          class="size-3 shrink-0 text-amber-600"
          title="Reminder"
        />
        <span class="truncate">{{ task.title }}</span>
      </span>
      <span class="hidden w-16 shrink-0 text-xs sm:block" :class="priorityClass(task.priority)">
        {{ priorityLabel(task.priority) }}
      </span>
      <span class="w-20 shrink-0 text-right text-xs text-zinc-500">{{ formatDue(task.dueAt) }}</span>
    </li>
  </ul>
</template>