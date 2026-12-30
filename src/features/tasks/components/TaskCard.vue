<script setup lang="ts">
import { Bell, GripVertical, Repeat } from "@lucide/vue";
import type { TaskSummary } from "@/shared/types/tasks";
import { formatDue, priorityClass, priorityLabel } from "@/features/tasks/utils/taskFormat";

defineProps<{
  task: TaskSummary;
  selected?: boolean;
  draggable?: boolean;
}>();

const emit = defineEmits<{
  select: [];
  contextmenu: [MouseEvent];
  dragstart: [DragEvent];
}>();
</script>

<template>
  <article
    class="group cursor-pointer rounded-md border border-zinc-200/80 bg-white p-3 text-left shadow-sm transition hover:border-brand-sage/60 dark:border-zinc-800 dark:bg-zinc-900"
    :class="selected ? 'ring-2 ring-brand-sage/70' : ''"
    :draggable="draggable"
    role="button"
    tabindex="0"
    @click="emit('select')"
    @keydown.enter.prevent="emit('select')"
    @contextmenu.prevent="emit('contextmenu', $event)"
    @dragstart="emit('dragstart', $event)"
  >
    <div class="flex items-start gap-2">
      <GripVertical
        v-if="draggable"
        class="mt-0.5 size-3.5 shrink-0 text-zinc-300 opacity-0 group-hover:opacity-100 dark:text-zinc-600"
        aria-hidden="true"
      />
      <div class="min-w-0 flex-1">
        <p class="truncate text-sm font-medium text-zinc-900 dark:text-zinc-50">{{ task.title }}</p>
        <div class="mt-2 flex flex-wrap items-center gap-2 text-[11px]">
          <span v-if="task.priority > 0" :class="priorityClass(task.priority)">
            {{ priorityLabel(task.priority) }}
          </span>
          <Repeat
            v-if="task.recurrenceRule"
            class="size-3 text-brand-sage"
            aria-label="Recurring"
            title="Recurring"
          />
          <Bell
            v-if="task.reminderMinutes != null"
            class="size-3 text-amber-600"
            aria-label="Reminder set"
            title="Reminder set"
          />
          <span v-if="task.dueAt" class="text-zinc-500">{{ formatDue(task.dueAt) }}</span>
          <span
            v-if="task.subtaskTotal > 0"
            class="rounded bg-zinc-100 px-1.5 py-0.5 text-zinc-600 dark:bg-zinc-800 dark:text-zinc-300"
          >
            {{ task.subtaskDone }}/{{ task.subtaskTotal }}
          </span>
          <span
            v-for="tag in task.tags.slice(0, 3)"
            :key="tag.id"
            class="rounded px-1.5 py-0.5"
            :style="{
              backgroundColor: (tag.color ?? '#819477') + '22',
              color: tag.color ?? '#819477',
            }"
          >
            {{ tag.name }}
          </span>
        </div>
      </div>
    </div>
  </article>
</template>