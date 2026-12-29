<script setup lang="ts">
import { computed, ref } from "vue";
import type { TaskStatus, TaskSummary } from "@/shared/types/tasks";
import { TASK_STATUSES } from "@/shared/types/tasks";
import TaskCard from "@/features/tasks/components/TaskCard.vue";
import HiButton from "@/shared/ui/HiButton.vue";
import HiInput from "@/shared/ui/HiInput.vue";

const props = defineProps<{
  tasks: TaskSummary[];
  selectedId: string | null;
}>();

const emit = defineEmits<{
  select: [string];
  reorder: [status: TaskStatus, orderedIds: string[]];
  quickAdd: [status: TaskStatus, title: string];
  contextmenu: [taskId: string, event: MouseEvent];
}>();

const dragId = ref<string | null>(null);
const quick = ref<Record<TaskStatus, string>>({
  todo: "",
  in_progress: "",
  done: "",
});

const columns = computed(() =>
  TASK_STATUSES.map((col) => ({
    ...col,
    items: props.tasks
      .filter((t) => t.status === col.value)
      .sort((a, b) => a.sortOrder - b.sortOrder),
  })),
);

function onDragStart(id: string, event: DragEvent) {
  dragId.value = id;
  event.dataTransfer?.setData("text/plain", id);
  event.dataTransfer!.effectAllowed = "move";
}

function onDrop(status: TaskStatus, column: TaskSummary[]) {
  const id = dragId.value;
  dragId.value = null;
  if (!id) return;
  const existing = column.map((t) => t.id).filter((x) => x !== id);
  emit("reorder", status, [id, ...existing]);
}

function allowDrop(event: DragEvent) {
  event.preventDefault();
}

function submitQuick(status: TaskStatus) {
  const title = quick.value[status].trim();
  if (!title) return;
  emit("quickAdd", status, title);
  quick.value[status] = "";
}

function keyboardMove(task: TaskSummary, dir: -1 | 1) {
  const order = ["todo", "in_progress", "done"] as TaskStatus[];
  const idx = order.indexOf(task.status);
  const next = order[idx + dir];
  if (!next) return;
  const targetCol = props.tasks.filter((t) => t.status === next).sort((a, b) => a.sortOrder - b.sortOrder);
  emit("reorder", next, [task.id, ...targetCol.map((t) => t.id)]);
}
</script>

<template>
  <div class="flex h-full min-h-0 gap-3 overflow-x-auto p-4">
    <section
      v-for="column in columns"
      :key="column.value"
      class="flex w-72 shrink-0 flex-col rounded-lg border border-zinc-200/80 bg-zinc-50/80 dark:border-zinc-800 dark:bg-zinc-900/40"
      @dragover="allowDrop"
      @drop="onDrop(column.value, column.items)"
    >
      <header class="flex items-center justify-between border-b border-zinc-200/80 px-3 py-2 dark:border-zinc-800">
        <h3 class="text-xs font-semibold uppercase tracking-wide text-brand-forest dark:text-brand-matcha">
          {{ column.label }}
          <span class="ml-1 font-normal text-zinc-500">{{ column.items.length }}</span>
        </h3>
      </header>
      <div class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto p-2">
        <TaskCard
          v-for="task in column.items"
          :key="task.id"
          :task="task"
          :selected="task.id === selectedId"
          draggable
          @select="emit('select', task.id)"
          @contextmenu="emit('contextmenu', task.id, $event)"
          @dragstart="onDragStart(task.id, $event)"
          @keydown.alt.arrow-left.prevent="keyboardMove(task, -1)"
          @keydown.alt.arrow-right.prevent="keyboardMove(task, 1)"
        />
      </div>
      <footer class="border-t border-zinc-200/80 p-2 dark:border-zinc-800">
        <form class="flex gap-1" @submit.prevent="submitQuick(column.value)">
          <HiInput
            v-model="quick[column.value]"
            class="min-w-0 flex-1"
            :placeholder="`Add to ${column.label}…`"
            aria-label="Quick add task"
          />
          <HiButton type="submit" size="sm" variant="secondary">Add</HiButton>
        </form>
      </footer>
    </section>
  </div>
</template>