<script setup lang="ts">
import { ref } from "vue";
import { Link2, StickyNote, ListTodo, X } from "@lucide/vue";
import { RouterLink } from "vue-router";
import * as api from "@/features/sql/api/sqlApi";
import { searchNotes } from "@/features/notes/api/notesApi";
import { tasksApi } from "@/features/tasks/api/tasksApi";
import type { LinkedNoteSummary, LinkedTaskSummary } from "@/shared/types/sql";
import HiButton from "@/shared/ui/HiButton.vue";
import { useErrorStore } from "@/app/stores/error";

const props = defineProps<{
  scriptId: string;
  linkedNotes: LinkedNoteSummary[];
  linkedTasks: LinkedTaskSummary[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  updated: [];
}>();

const errorStore = useErrorStore();
const noteQuery = ref("");
const taskQuery = ref("");
const notePicker = ref(false);
const taskPicker = ref(false);

async function addNote() {
  const q = noteQuery.value.trim();
  if (!q) return;
  try {
    const result = await searchNotes(q);
    const match = result.hits[0];
    if (!match) return;
    await api.linkScriptNote(props.scriptId, match.noteId);
    noteQuery.value = "";
    notePicker.value = false;
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Linking note");
  }
}

async function addTask() {
  const q = taskQuery.value.trim();
  if (!q) return;
  try {
    const tasks = await tasksApi.listTasks({ query: q });
    const match = tasks.find((t) => t.title.toLowerCase().includes(q.toLowerCase())) ?? tasks[0];
    if (!match) return;
    await api.linkScriptTask(props.scriptId, match.id);
    taskQuery.value = "";
    taskPicker.value = false;
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Linking task");
  }
}

async function removeNote(noteId: string) {
  try {
    await api.unlinkScriptNote(props.scriptId, noteId);
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Unlinking note");
  }
}

async function removeTask(taskId: string) {
  try {
    await api.unlinkScriptTask(props.scriptId, taskId);
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Unlinking task");
  }
}
</script>

<template>
  <section class="space-y-2 border-t border-zinc-200 pt-2 dark:border-zinc-800">
    <div class="flex items-center gap-2 text-xs font-medium uppercase tracking-wide text-zinc-500">
      <Link2 class="size-3.5" aria-hidden="true" />
      Links
    </div>
    <div class="space-y-1">
      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-zinc-500">Notes</span>
        <HiButton
          v-if="!disabled"
          size="sm"
          variant="ghost"
          @click="notePicker = !notePicker"
        >
          Add
        </HiButton>
      </div>
      <form v-if="notePicker && !disabled" class="flex gap-1" @submit.prevent="addNote">
        <input
          v-model="noteQuery"
          type="search"
          placeholder="Search note title"
          class="min-w-0 flex-1 rounded border border-zinc-300 px-2 py-1 text-xs dark:border-zinc-700 dark:bg-zinc-900"
        />
        <HiButton size="sm" type="submit">Link</HiButton>
      </form>
      <ul v-if="linkedNotes.length" class="space-y-1">
        <li
          v-for="note in linkedNotes"
          :key="note.id"
          class="flex items-center gap-1 rounded bg-zinc-100 px-2 py-1 text-xs dark:bg-zinc-900"
        >
          <StickyNote class="size-3 shrink-0 text-zinc-400" />
          <RouterLink :to="`/notes?note=${note.id}`" class="min-w-0 flex-1 truncate hover:underline">
            {{ note.title }}
          </RouterLink>
          <button
            v-if="!disabled"
            type="button"
            class="rounded p-0.5 text-zinc-400 hover:text-zinc-700"
            aria-label="Unlink note"
            @click="removeNote(note.id)"
          >
            <X class="size-3" />
          </button>
        </li>
      </ul>
      <p v-else class="text-xs text-zinc-400">No linked notes.</p>
    </div>
    <div class="space-y-1">
      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-zinc-500">Tasks</span>
        <HiButton
          v-if="!disabled"
          size="sm"
          variant="ghost"
          @click="taskPicker = !taskPicker"
        >
          Add
        </HiButton>
      </div>
      <form v-if="taskPicker && !disabled" class="flex gap-1" @submit.prevent="addTask">
        <input
          v-model="taskQuery"
          type="search"
          placeholder="Search task title"
          class="min-w-0 flex-1 rounded border border-zinc-300 px-2 py-1 text-xs dark:border-zinc-700 dark:bg-zinc-900"
        />
        <HiButton size="sm" type="submit">Link</HiButton>
      </form>
      <ul v-if="linkedTasks.length" class="space-y-1">
        <li
          v-for="task in linkedTasks"
          :key="task.id"
          class="flex items-center gap-1 rounded bg-zinc-100 px-2 py-1 text-xs dark:bg-zinc-900"
        >
          <ListTodo class="size-3 shrink-0 text-zinc-400" />
          <RouterLink :to="`/tasks?task=${task.id}`" class="min-w-0 flex-1 truncate hover:underline">
            {{ task.title }}
          </RouterLink>
          <button
            v-if="!disabled"
            type="button"
            class="rounded p-0.5 text-zinc-400 hover:text-zinc-700"
            aria-label="Unlink task"
            @click="removeTask(task.id)"
          >
            <X class="size-3" />
          </button>
        </li>
      </ul>
      <p v-else class="text-xs text-zinc-400">No linked tasks.</p>
    </div>
  </section>
</template>