<script setup lang="ts">
import { computed, ref } from "vue";
import {
  Download,
  History,
  RotateCcw,
  Star,
  TriangleAlert,
  X,
} from "@lucide/vue";
import type { LinkedNoteSummary, LinkedTaskSummary, ScriptDetail, SqlDialect } from "@/shared/types/sql";
import SqlLinksPanel from "@/features/sql/components/SqlLinksPanel.vue";
import SqlVersionsPanel from "@/features/sql/components/SqlVersionsPanel.vue";
import { SQL_DIALECT_OPTIONS } from "@/shared/types/sql";
import type { Tag } from "@/shared/types/notes";
import type { SaveState } from "@/features/sql/stores/sqlStore";
import SqlEditor from "@/features/sql/components/SqlEditor.vue";
import HiButton from "@/shared/ui/HiButton.vue";
import { formatRelativeTime } from "@/features/notes/utils/markdown";

const props = defineProps<{
  detail: ScriptDetail | null;
  openTabIds: string[];
  tabDirty: Record<string, boolean>;
  tabTitle: (id: string) => string;
  activeId: string | null;
  title: string;
  body: string;
  description: string;
  dialect: string;
  dbVersion: string;
  saveState: SaveState;
  saveError: string | null;
  lastSavedAt: number | null;
  loading: boolean;
  externalNotice: boolean;
  allTags: Tag[];
  trashMode: boolean;
  archivedMode: boolean;
  linkedNotes: LinkedNoteSummary[];
  linkedTasks: LinkedTaskSummary[];
  versionsOpen: boolean;
}>();

const emit = defineEmits<{
  "update:title": [value: string];
  "update:body": [value: string];
  "update:description": [value: string];
  "update:dialect": [value: string];
  "update:dbVersion": [value: string];
  save: [];
  selectTab: [id: string];
  closeTab: [id: string];
  toggleFavorite: [];
  setTags: [tagIds: string[]];
  createTag: [name: string];
  export: [];
  reload: [];
  overwrite: [];
  trash: [];
  restore: [];
  purge: [];
  duplicate: [];
  dismissExternal: [];
  toggleVersions: [];
  linksUpdated: [];
  versionRestored: [];
  unarchive: [];
}>();

const tagPickerOpen = ref(false);
const newTagInput = ref("");

const activeTagIds = computed(() => new Set(props.detail?.script.tags.map((t) => t.id) ?? []));

const credentialHint = computed(() => {
  const text = `${props.body}\n${props.description}`;
  return /password\s*=|pwd\s*=|secret\s*=|api[_-]?key\s*=/i.test(text);
});

const saveLabel = computed(() => {
  switch (props.saveState) {
    case "saving":
      return "Saving…";
    case "dirty":
      return "Unsaved changes";
    case "saved":
      return props.lastSavedAt
        ? `Saved ${formatRelativeTime(new Date(props.lastSavedAt).toISOString())}`
        : "Saved";
    case "error":
      return "Save failed";
    case "conflict":
      return "Changed on disk";
    default:
      return "Saved";
  }
});

const readOnly = computed(
  () => props.loading || props.saveState === "conflict" || props.trashMode || props.archivedMode,
);

function toggleTag(tagId: string) {
  if (!props.detail) return;
  const ids = new Set(activeTagIds.value);
  if (ids.has(tagId)) ids.delete(tagId);
  else ids.add(tagId);
  emit("setTags", [...ids]);
}

function submitNewTag() {
  const name = newTagInput.value.trim().replace(/^#/, "");
  if (!name) return;
  newTagInput.value = "";
  tagPickerOpen.value = false;
  emit("createTag", name);
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col bg-white dark:bg-zinc-950">
  <div
      v-if="openTabIds.length > 0"
      class="flex shrink-0 items-end gap-px overflow-x-auto border-b border-zinc-200 bg-zinc-50 px-1 pt-1 dark:border-zinc-800 dark:bg-zinc-900/80"
      role="tablist"
    >
      <button
        v-for="tabId in openTabIds"
        :key="tabId"
        type="button"
        role="tab"
        class="group flex max-w-[200px] items-center gap-1 rounded-t-md border border-b-0 px-2 py-1 text-left text-xs"
        :class="
          activeId === tabId
            ? 'border-zinc-200 bg-white text-zinc-900 dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-100'
            : 'border-transparent bg-transparent text-zinc-500 hover:bg-zinc-100 dark:text-zinc-400 dark:hover:bg-zinc-800'
        "
        :aria-selected="activeId === tabId"
        @click="emit('selectTab', tabId)"
      >
        <span v-if="tabDirty[tabId]" class="size-1.5 shrink-0 rounded-full bg-amber-500" aria-label="Unsaved" />
        <span class="truncate">{{ tabTitle(tabId) }}</span>
        <button
          type="button"
          class="ml-0.5 shrink-0 rounded p-0.5 opacity-0 hover:bg-zinc-200 group-hover:opacity-100 dark:hover:bg-zinc-700"
          :aria-label="`Close ${tabTitle(tabId)}`"
          @click.stop="emit('closeTab', tabId)"
        >
          <X class="size-3" />
        </button>
      </button>
    </div>

    <div v-if="!detail && !loading" class="flex flex-1 items-center justify-center p-8 text-center">
      <p class="text-sm text-zinc-500 dark:text-zinc-400">
        Select a script from the list or create a new one. SQL is stored locally and never executed from this app.
      </p>
    </div>

    <template v-else-if="detail">
      <header class="shrink-0 space-y-2 border-b border-zinc-200 px-4 py-3 dark:border-zinc-800">
        <button
          v-if="credentialHint"
          type="button"
          class="flex w-full items-start gap-2 rounded-md border border-amber-300/80 bg-amber-50 px-3 py-2 text-left text-xs text-amber-900 dark:border-amber-600/50 dark:bg-amber-950/40 dark:text-amber-100"
        >
          <TriangleAlert class="mt-0.5 size-4 shrink-0" aria-hidden="true" />
          <span>This script may contain credentials. It stays offline on your machine — avoid sharing the file.</span>
        </button>

        <div
          v-if="externalNotice"
          class="flex items-center gap-2 rounded-md bg-sky-50 px-3 py-2 text-xs text-sky-900 dark:bg-sky-950/50 dark:text-sky-100"
        >
          <span class="flex-1">The file on disk was newer when this script opened; the editor loaded that version.</span>
          <button type="button" class="underline" @click="emit('dismissExternal')">Dismiss</button>
        </div>

        <div
          v-if="saveState === 'conflict'"
          class="rounded-md border border-red-200 bg-red-50 px-3 py-2 text-xs text-red-900 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-100"
        >
          <p>{{ saveError }}</p>
          <div class="mt-2 flex flex-wrap gap-2">
            <HiButton size="sm" variant="secondary" @click="emit('reload')">
              <RotateCcw class="size-3.5" />
              Reload from disk
            </HiButton>
            <HiButton size="sm" @click="emit('overwrite')">Keep my edits</HiButton>
          </div>
        </div>

        <div class="flex flex-wrap items-start gap-3">
          <input
            :value="title"
            type="text"
            class="min-w-0 flex-1 border-0 bg-transparent text-lg font-semibold text-zinc-900 placeholder:text-zinc-400 focus:outline-none focus:ring-0 dark:text-zinc-50"
            placeholder="Script title"
            :disabled="trashMode"
            aria-label="Script title"
            @input="emit('update:title', ($event.target as HTMLInputElement).value)"
          />
          <div class="flex flex-wrap items-center gap-2">
            <button
              type="button"
              class="rounded p-1.5 text-zinc-400 transition hover:text-amber-500"
              :class="detail.script.isFavorite ? 'text-amber-500' : ''"
              :title="detail.script.isFavorite ? 'Remove favorite' : 'Add favorite'"
              @click="emit('toggleFavorite')"
            >
              <Star class="size-4" :fill="detail.script.isFavorite ? 'currentColor' : 'none'" />
            </button>
            <span class="text-xs" :class="saveState === 'error' ? 'text-red-600' : 'text-zinc-500'">
              {{ saveLabel }}
            </span>
          </div>
        </div>

        <div class="grid gap-2 sm:grid-cols-2">
          <label class="block text-xs text-zinc-500 dark:text-zinc-400">
            Dialect
            <select
              :value="dialect"
              class="mt-0.5 w-full rounded-md border border-zinc-300 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
              :disabled="trashMode"
              @change="emit('update:dialect', ($event.target as HTMLSelectElement).value)"
            >
              <option v-for="opt in SQL_DIALECT_OPTIONS" :key="opt.value" :value="opt.value">
                {{ opt.label }}
              </option>
            </select>
          </label>
          <label class="block text-xs text-zinc-500 dark:text-zinc-400">
            Database version (optional)
            <input
              :value="dbVersion"
              type="text"
              placeholder="e.g. Oracle 19c, MySQL 8.0"
              class="mt-0.5 w-full rounded-md border border-zinc-300 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
              :disabled="trashMode"
              @input="emit('update:dbVersion', ($event.target as HTMLInputElement).value)"
            />
          </label>
        </div>

        <textarea
          :value="description"
          rows="2"
          placeholder="Short description (indexed for search)"
          class="w-full resize-none rounded-md border border-zinc-200 bg-zinc-50 px-2 py-1.5 text-sm dark:border-zinc-800 dark:bg-zinc-900/50"
          :disabled="trashMode"
          @input="emit('update:description', ($event.target as HTMLTextAreaElement).value)"
        />

        <div class="flex flex-wrap items-center gap-2">
          <div class="relative">
            <HiButton size="sm" variant="secondary" :disabled="trashMode" @click="tagPickerOpen = !tagPickerOpen">
              Tags
            </HiButton>
            <div
              v-if="tagPickerOpen"
              class="absolute left-0 z-20 mt-1 max-h-48 w-56 overflow-y-auto rounded-md border border-zinc-200 bg-white p-2 shadow-lg dark:border-zinc-700 dark:bg-zinc-900"
            >
              <label
                v-for="tag in allTags"
                :key="tag.id"
                class="flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-sm hover:bg-zinc-100 dark:hover:bg-zinc-800"
              >
                <input
                  type="checkbox"
                  :checked="activeTagIds.has(tag.id)"
                  @change="toggleTag(tag.id)"
                />
                <span>{{ tag.name }}</span>
              </label>
              <form class="mt-2 flex gap-1 border-t border-zinc-100 pt-2 dark:border-zinc-800" @submit.prevent="submitNewTag">
                <input
                  v-model="newTagInput"
                  type="text"
                  placeholder="New tag"
                  class="min-w-0 flex-1 rounded border border-zinc-300 px-2 py-1 text-xs dark:border-zinc-600 dark:bg-zinc-950"
                />
                <button type="submit" class="rounded bg-zinc-900 px-2 text-xs text-white dark:bg-zinc-100 dark:text-zinc-900">
                  Add
                </button>
              </form>
            </div>
          </div>
          <HiButton
            v-if="!trashMode && !archivedMode"
            size="sm"
            variant="secondary"
            @click="emit('toggleVersions')"
          >
            <History class="size-3.5" />
            History
          </HiButton>
          <HiButton v-if="!trashMode && !archivedMode" size="sm" variant="secondary" @click="emit('export')">
            <Download class="size-3.5" />
            Export
          </HiButton>
          <HiButton v-if="!trashMode && !archivedMode" size="sm" variant="secondary" @click="emit('duplicate')">
            Duplicate
          </HiButton>
          <HiButton v-if="archivedMode" size="sm" @click="emit('unarchive')">Restore from archive</HiButton>
          <HiButton v-if="!trashMode" size="sm" variant="danger" @click="emit('trash')">Move to trash</HiButton>
          <HiButton v-if="trashMode" size="sm" @click="emit('restore')">Restore</HiButton>
          <HiButton v-if="trashMode" size="sm" variant="danger" @click="emit('purge')">Delete permanently</HiButton>
        </div>
        <div v-if="detail.script.tags.length > 0" class="flex flex-wrap gap-1">
          <span
            v-for="tag in detail.script.tags"
            :key="tag.id"
            class="rounded px-1.5 py-px text-[10px] font-medium"
            :style="{
              backgroundColor: (tag.color ?? '#71717a') + '22',
              color: tag.color ?? '#71717a',
            }"
          >
            #{{ tag.name }}
          </span>
        </div>
        <SqlLinksPanel
          v-if="!trashMode"
          :script-id="detail.script.id"
          :linked-notes="linkedNotes"
          :linked-tasks="linkedTasks"
          :disabled="archivedMode"
          @updated="emit('linksUpdated')"
        />
      </header>

      <div v-if="loading" class="flex min-h-0 flex-1 items-center justify-center text-sm text-zinc-500">
        Loading script…
      </div>
      <div v-else class="flex min-h-0 flex-1 flex-col">
        <SqlEditor
          class="min-h-0 flex-1"
          :model-value="body"
          :dialect="(dialect as SqlDialect)"
          :read-only="readOnly"
          aria-label="SQL script body"
          @update:model-value="(v) => emit('update:body', v)"
          @save="emit('save')"
        />
        <SqlVersionsPanel
          :script-id="detail.script.id"
          :current-body="body"
          :open="versionsOpen"
          @restore="emit('versionRestored')"
          @close="emit('toggleVersions')"
        />
      </div>
    </template>
  </div>
</template>