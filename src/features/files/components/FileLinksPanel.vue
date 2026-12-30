<script setup lang="ts">
import { ref } from "vue";
import { Database, Link2, StickyNote, ListTodo, X } from "@lucide/vue";
import { RouterLink } from "vue-router";
import * as filesApi from "@/features/files/api/filesApi";
import { searchNotes } from "@/features/notes/api/notesApi";
import { tasksApi } from "@/features/tasks/api/tasksApi";
import { searchScripts } from "@/features/sql/api/sqlApi";
import type { FileLinkedNote, FileLinkedScript, FileLinkedTask } from "@/shared/types/files";
import HiButton from "@/shared/ui/HiButton.vue";
import { useErrorStore } from "@/app/stores/error";

const props = defineProps<{
  fileId: string;
  linkedNotes: FileLinkedNote[];
  linkedTasks: FileLinkedTask[];
  linkedScripts: FileLinkedScript[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  updated: [];
}>();

const errorStore = useErrorStore();
const noteQuery = ref("");
const taskQuery = ref("");
const scriptQuery = ref("");
const notePicker = ref(false);
const taskPicker = ref(false);
const scriptPicker = ref(false);

async function addNote() {
  const q = noteQuery.value.trim();
  if (!q) return;
  try {
    const result = await searchNotes(q);
    const match = result.hits[0];
    if (!match) return;
    await filesApi.linkFileNote(props.fileId, match.noteId);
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
    await filesApi.linkFileTask(props.fileId, match.id);
    taskQuery.value = "";
    taskPicker.value = false;
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Linking task");
  }
}

async function addScript() {
  const q = scriptQuery.value.trim();
  if (!q) return;
  try {
    const result = await searchScripts(q);
    const match = result.hits[0];
    if (!match) return;
    await filesApi.linkFileScript(props.fileId, match.scriptId);
    scriptQuery.value = "";
    scriptPicker.value = false;
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Linking SQL script");
  }
}

async function removeNote(noteId: string) {
  try {
    await filesApi.unlinkFileNote(props.fileId, noteId);
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Unlinking note");
  }
}

async function removeTask(taskId: string) {
  try {
    await filesApi.unlinkFileTask(props.fileId, taskId);
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Unlinking task");
  }
}

async function removeScript(scriptId: string) {
  try {
    await filesApi.unlinkFileScript(props.fileId, scriptId);
    emit("updated");
  } catch (err) {
    errorStore.report(err, "Unlinking script");
  }
}
</script>

<template>
  <section class="space-y-2 border-t border-zinc-200 pt-3 dark:border-zinc-800">
    <div class="flex items-center gap-2 text-xs font-medium uppercase tracking-wide text-zinc-500">
      <Link2 class="size-3.5" aria-hidden="true" />
      Links
    </div>

    <div class="space-y-1">
      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-zinc-500">Notes</span>
        <HiButton v-if="!disabled" size="sm" variant="ghost" @click="notePicker = !notePicker">Add</HiButton>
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
        <HiButton v-if="!disabled" size="sm" variant="ghost" @click="taskPicker = !taskPicker">Add</HiButton>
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

    <div class="space-y-1">
      <div class="flex items-center justify-between gap-2">
        <span class="text-xs text-zinc-500">SQL scripts</span>
        <HiButton v-if="!disabled" size="sm" variant="ghost" @click="scriptPicker = !scriptPicker">Add</HiButton>
      </div>
      <form v-if="scriptPicker && !disabled" class="flex gap-1" @submit.prevent="addScript">
        <input
          v-model="scriptQuery"
          type="search"
          placeholder="Search script"
          class="min-w-0 flex-1 rounded border border-zinc-300 px-2 py-1 text-xs dark:border-zinc-700 dark:bg-zinc-900"
        />
        <HiButton size="sm" type="submit">Link</HiButton>
      </form>
      <ul v-if="linkedScripts.length" class="space-y-1">
        <li
          v-for="script in linkedScripts"
          :key="script.id"
          class="flex items-center gap-1 rounded bg-zinc-100 px-2 py-1 text-xs dark:bg-zinc-900"
        >
          <Database class="size-3 shrink-0 text-zinc-400" />
          <RouterLink :to="`/sql?script=${script.id}`" class="min-w-0 flex-1 truncate hover:underline">
            {{ script.title }}
          </RouterLink>
          <button
            v-if="!disabled"
            type="button"
            class="rounded p-0.5 text-zinc-400 hover:text-zinc-700"
            aria-label="Unlink script"
            @click="removeScript(script.id)"
          >
            <X class="size-3" />
          </button>
        </li>
      </ul>
      <p v-else class="text-xs text-zinc-400">No linked SQL scripts.</p>
    </div>
  </section>
</template>