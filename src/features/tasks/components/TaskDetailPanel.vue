<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { ExternalLink, Link2, Plus, Trash2 } from "@lucide/vue";
import type { ProjectSummary, TaskDetail } from "@/shared/types/tasks";
import { TASK_PRIORITIES, TASK_STATUSES } from "@/shared/types/tasks";
import {
  TASK_REMINDER_OPTIONS,
  recurrencePresetFromRule,
  recurrenceRuleFromPreset,
  type TaskRecurrencePreset,
} from "@/features/tasks/utils/recurrence";
import { Bell, Repeat } from "@lucide/vue";
import type { Tag } from "@/shared/types/notes";
import HiButton from "@/shared/ui/HiButton.vue";
import HiInput from "@/shared/ui/HiInput.vue";
import { listNotes } from "@/features/notes/api/notesApi";
import { useErrorStore } from "@/app/stores/error";
import { tasksApi } from "@/features/tasks/api/tasksApi";

const props = defineProps<{
  detail: TaskDetail | null;
  loading: boolean;
  projects: ProjectSummary[];
  tags: Tag[];
  readOnly?: boolean;
}>();

const emit = defineEmits<{
  save: [payload: {
    title: string;
    description: string;
    status: string;
    priority: number;
    projectId: string | null;
    startAt: string | null;
    dueAt: string | null;
    recurrenceRule: string | null;
    reminderMinutes: number | null;
  }];
  duplicate: [];
  archive: [];
  trash: [];
  "update:tags": [string[]];
  "subtask:add": [title: string];
  "subtask:toggle": [id: string, done: boolean];
  refresh: [];
}>();

const router = useRouter();
const errorStore = useErrorStore();
const subtaskTitle = ref("");

const draft = reactive({
  title: "",
  description: "",
  status: "todo",
  priority: 0,
  projectId: null as string | null,
  startAt: "",
  dueAt: "",
  recurrencePreset: "none" as TaskRecurrencePreset,
  reminderMinutes: null as number | null,
});

watch(
  () => props.detail,
  (d) => {
    if (!d) return;
    draft.title = d.task.title;
    draft.description = d.description;
    draft.status = d.task.status;
    draft.priority = d.task.priority;
    draft.projectId = d.task.projectId;
    draft.startAt = d.task.startAt?.slice(0, 16) ?? "";
    draft.dueAt = d.task.dueAt?.slice(0, 16) ?? "";
    draft.recurrencePreset = recurrencePresetFromRule(d.task.recurrenceRule);
    draft.reminderMinutes = d.task.reminderMinutes;
  },
  { immediate: true },
);

const selectedTagIds = computed(() => props.detail?.task.tags.map((t) => t.id) ?? []);

function isoOrNull(local: string): string | null {
  if (!local.trim()) return null;
  const d = new Date(local);
  return Number.isNaN(d.getTime()) ? null : d.toISOString();
}

function save() {
  emit("save", {
    title: draft.title,
    description: draft.description,
    status: draft.status,
    priority: draft.priority,
    projectId: draft.projectId,
    startAt: isoOrNull(draft.startAt),
    dueAt: isoOrNull(draft.dueAt),
    recurrenceRule: recurrenceRuleFromPreset(draft.recurrencePreset),
    reminderMinutes: draft.reminderMinutes,
  });
}

async function attachNote() {
  if (!props.detail) return;
  try {
    const notes = await listNotes({});
    if (notes.length === 0) {
      window.alert("No notes available. Create a note first.");
      return;
    }
    const pick = window.prompt(
      `Enter note title to link (exact match).\n${notes.slice(0, 8).map((n) => n.title).join("\n")}`,
    );
    if (!pick) return;
    const match = notes.find((n) => n.title === pick.trim());
    if (!match) {
      errorStore.report(new Error("Note not found"), "Link note");
      return;
    }
    await tasksApi.linkNote(props.detail.task.id, match.id);
    emit("refresh");
  } catch (err) {
    errorStore.report(err, "Link note");
  }
}

async function createLinkedNote() {
  if (!props.detail) return;
  try {
    await tasksApi.createNoteForTask(props.detail.task.id);
    emit("refresh");
  } catch (err) {
    errorStore.report(err, "Create note");
  }
}

async function unlink(noteId: string) {
  if (!props.detail) return;
  try {
    await tasksApi.unlinkNote(props.detail.task.id, noteId);
    emit("refresh");
  } catch (err) {
    errorStore.report(err, "Unlink note");
  }
}

function openNote(id: string) {
  void router.push({ name: "notes", query: { note: id } });
}

function toggleTag(tagId: string) {
  const set = new Set(selectedTagIds.value);
  if (set.has(tagId)) set.delete(tagId);
  else set.add(tagId);
  emit("update:tags", [...set]);
}
</script>

<template>
  <div v-if="!detail" class="flex h-full items-center justify-center text-sm text-zinc-500">
    Select a task to view details.
  </div>
  <div v-else-if="loading" class="p-6 text-sm text-zinc-500">Loading…</div>
  <div v-else class="flex h-full flex-col overflow-y-auto bg-white p-5 dark:bg-zinc-950">
    <HiInput v-model="draft.title" class="mb-3 text-base font-semibold" :disabled="readOnly" />

    <div class="mb-3 grid gap-2 sm:grid-cols-2">
      <label class="text-xs text-zinc-500">
        Status
        <select
          v-model="draft.status"
          class="mt-1 w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly"
        >
          <option v-for="s in TASK_STATUSES" :key="s.value" :value="s.value">{{ s.label }}</option>
        </select>
      </label>
      <label class="text-xs text-zinc-500">
        Priority
        <select
          v-model.number="draft.priority"
          class="mt-1 w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly"
        >
          <option v-for="p in TASK_PRIORITIES" :key="p.value" :value="p.value">{{ p.label }}</option>
        </select>
      </label>
      <label class="text-xs text-zinc-500">
        Project
        <select
          v-model="draft.projectId"
          class="mt-1 w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly"
        >
          <option :value="null">Inbox</option>
          <option v-for="p in projects" :key="p.id" :value="p.id">{{ p.name }}</option>
        </select>
      </label>
      <label class="text-xs text-zinc-500">
        Due
        <input
          v-model="draft.dueAt"
          type="datetime-local"
          class="mt-1 w-full rounded-md border border-zinc-200 px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly"
        />
      </label>
      <label class="text-xs text-zinc-500">
        <span class="inline-flex items-center gap-1">
          <Repeat class="size-3" aria-hidden="true" />
          Repeats
        </span>
        <select
          v-model="draft.recurrencePreset"
          class="mt-1 w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly"
        >
          <option value="none">Does not repeat</option>
          <option value="daily">Daily</option>
          <option value="weekly">Weekly</option>
          <option value="monthly">Monthly</option>
        </select>
      </label>
      <label class="text-xs text-zinc-500">
        <span class="inline-flex items-center gap-1">
          <Bell class="size-3" aria-hidden="true" />
          Reminder
        </span>
        <select
          :value="draft.reminderMinutes === null ? '' : String(draft.reminderMinutes)"
          class="mt-1 w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
          :disabled="readOnly || !draft.dueAt"
          @change="
            draft.reminderMinutes =
              ($event.target as HTMLSelectElement).value === ''
                ? null
                : Number(($event.target as HTMLSelectElement).value)
          "
        >
          <option
            v-for="opt in TASK_REMINDER_OPTIONS"
            :key="String(opt.value)"
            :value="opt.value === null ? '' : String(opt.value)"
          >
            {{ opt.label }}
          </option>
        </select>
      </label>
    </div>

    <label class="mb-3 block text-xs text-zinc-500">
      Description (Markdown)
      <textarea
        v-model="draft.description"
        rows="6"
        class="mt-1 w-full resize-y rounded-md border border-zinc-200 px-3 py-2 font-mono text-sm dark:border-zinc-700 dark:bg-zinc-900"
        :disabled="readOnly"
      />
    </label>

    <section class="mb-4">
      <h4 class="mb-2 text-xs font-semibold uppercase tracking-wide text-zinc-500">Subtasks</h4>
      <ul class="space-y-1 text-sm">
        <li v-for="sub in detail.subtasks" :key="sub.id" class="flex items-center gap-2">
          <input
            type="checkbox"
            :checked="sub.status === 'done'"
            @change="emit('subtask:toggle', sub.id, ($event.target as HTMLInputElement).checked)"
          />
          <span :class="sub.status === 'done' ? 'line-through text-zinc-400' : ''">{{ sub.title }}</span>
        </li>
      </ul>
      <form class="mt-2 flex gap-2" @submit.prevent="emit('subtask:add', subtaskTitle); subtaskTitle = ''">
        <HiInput v-model="subtaskTitle" placeholder="Add subtask…" class="flex-1" />
        <HiButton type="submit" size="sm" variant="secondary">Add</HiButton>
      </form>
    </section>

    <section class="mb-4">
      <div class="mb-2 flex items-center justify-between">
        <h4 class="text-xs font-semibold uppercase tracking-wide text-zinc-500">Linked notes</h4>
        <div class="flex gap-1">
          <HiButton size="sm" variant="ghost" title="Create note from task" @click="createLinkedNote">
            <Plus class="size-4" />
          </HiButton>
          <HiButton size="sm" variant="ghost" title="Link existing note" @click="attachNote">
            <Link2 class="size-4" />
          </HiButton>
        </div>
      </div>
      <ul class="space-y-1 text-sm">
        <li v-for="note in detail.linkedNotes" :key="note.id" class="flex items-center gap-2">
          <button type="button" class="flex min-w-0 flex-1 items-center gap-1 text-left hover:underline" @click="openNote(note.id)">
            <ExternalLink class="size-3.5 shrink-0" />
            <span class="truncate">{{ note.title }}</span>
          </button>
          <button type="button" class="text-zinc-400 hover:text-red-600" @click="unlink(note.id)">
            <Trash2 class="size-3.5" />
          </button>
        </li>
      </ul>
    </section>

    <section class="mb-4">
      <h4 class="mb-2 text-xs font-semibold uppercase tracking-wide text-zinc-500">Tags</h4>
      <div class="flex flex-wrap gap-1">
        <button
          v-for="tag in tags"
          :key="tag.id"
          type="button"
          class="rounded px-2 py-0.5 text-xs"
          :class="selectedTagIds.includes(tag.id) ? 'ring-2 ring-brand-sage' : 'opacity-60'"
          :style="{ backgroundColor: (tag.color ?? '#819477') + '33' }"
          @click="toggleTag(tag.id)"
        >
          {{ tag.name }}
        </button>
      </div>
    </section>

    <footer class="mt-auto flex flex-wrap gap-2 border-t border-zinc-200 pt-4 dark:border-zinc-800">
      <HiButton v-if="!readOnly" @click="save">Save</HiButton>
      <HiButton variant="secondary" size="sm" @click="emit('duplicate')">Duplicate</HiButton>
      <HiButton variant="secondary" size="sm" @click="emit('archive')">Archive</HiButton>
      <HiButton variant="danger" size="sm" @click="emit('trash')">Delete</HiButton>
    </footer>
  </div>
</template>