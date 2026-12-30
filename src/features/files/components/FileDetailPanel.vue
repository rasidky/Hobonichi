<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Download, FolderOpen, Star, TriangleAlert } from "@lucide/vue";
import type { FileDetail } from "@/shared/types/files";
import type { Tag } from "@/shared/types/notes";
import { formatBytes, extLabel } from "@/features/files/utils/format";
import HiButton from "@/shared/ui/HiButton.vue";
import FileLinksPanel from "@/features/files/components/FileLinksPanel.vue";
import * as filesApi from "@/features/files/api/filesApi";

const props = defineProps<{
  detail: FileDetail | null;
  loading: boolean;
  allTags: Tag[];
  trashMode: boolean;
}>();

const emit = defineEmits<{
  save: [payload: {
    displayName: string;
    description: string;
    archiveDate: string;
    reportingDate: string;
  }];
  toggleFavorite: [];
  setTags: [tagIds: string[]];
  linksUpdated: [];
  export: [];
  trash: [];
  restore: [];
  purge: [];
}>();

const displayName = ref("");
const description = ref("");
const archiveDate = ref("");
const reportingDate = ref("");
const tagOpen = ref(false);

watch(
  () => props.detail?.file.id,
  () => {
    if (!props.detail) return;
    displayName.value = props.detail.file.displayName;
    description.value = props.detail.file.description;
    archiveDate.value = props.detail.file.archiveDate ?? "";
    reportingDate.value = props.detail.file.reportingDate ?? "";
  },
  { immediate: true },
);

const refWarning = computed(
  () => props.detail?.file.storageMode === "referenced" && props.detail.file.refStatus !== "ok",
);

function save() {
  emit("save", {
    displayName: displayName.value,
    description: description.value,
    archiveDate: archiveDate.value,
    reportingDate: reportingDate.value,
  });
}

async function openWithSystem() {
  if (!props.detail) return;
  await filesApi.openFile(props.detail.file.id);
}

async function reveal() {
  if (!props.detail) return;
  await filesApi.revealFile(props.detail.file.id);
}

function toggleTag(tagId: string) {
  if (!props.detail) return;
  const ids = new Set(props.detail.file.tags.map((t) => t.id));
  if (ids.has(tagId)) ids.delete(tagId);
  else ids.add(tagId);
  emit("setTags", [...ids]);
}
</script>

<template>
  <h2 v-if="!detail && !loading" class="flex flex-1 items-center justify-center text-sm text-zinc-500">
    Select a file to view metadata.
  </h2>
  <div v-else-if="detail" class="flex h-full min-h-0 flex-col overflow-y-auto p-4">
    <div
      v-if="refWarning"
      class="mb-3 flex gap-2 rounded-md border border-amber-300 bg-amber-50 px-3 py-2 text-xs text-amber-900 dark:border-amber-700 dark:bg-amber-950/40 dark:text-amber-100"
    >
      <TriangleAlert class="size-4 shrink-0" />
      <span>External reference is {{ detail.file.refStatus ?? "unavailable" }}. Repair the path on disk or re-import.</span>
    </div>

    <div class="flex items-start gap-2">
      <input
        v-model="displayName"
        type="text"
        class="min-w-0 flex-1 border-0 bg-transparent text-lg font-semibold focus:outline-none"
        :disabled="trashMode"
        @blur="save"
      />
      <button type="button" class="rounded p-1" @click="emit('toggleFavorite')">
        <Star class="size-5" :class="detail.file.isFavorite ? 'text-amber-500' : 'text-zinc-300'" :fill="detail.file.isFavorite ? 'currentColor' : 'none'" />
      </button>
    </div>

    <p class="mt-1 text-xs text-zinc-500">
      {{ extLabel(detail.file.fileExtension) }} · {{ formatBytes(detail.file.sizeBytes) }} ·
      {{ detail.file.storageMode === 'managed' ? 'Managed copy' : 'Referenced path' }}
    </p>
    <p class="mt-1 break-all font-mono text-[10px] text-zinc-400" :title="detail.absolutePath">
      {{ detail.absolutePath }}
    </p>

    <label class="mt-4 block text-xs text-zinc-500">Description</label>
    <textarea
      v-model="description"
      rows="3"
      class="mt-1 w-full rounded-md border border-zinc-300 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
      :disabled="trashMode"
      @blur="save"
    />

    <p class="mt-3 grid grid-cols-2 gap-2 text-xs">
      <label class="text-zinc-500">Archive date
        <input v-model="archiveDate" type="date" class="mt-0.5 w-full rounded border border-zinc-300 px-2 py-1 dark:border-zinc-700 dark:bg-zinc-900" @change="save" />
      </label>
      <label class="text-zinc-500">Reporting date
        <input v-model="reportingDate" type="date" class="mt-0.5 w-full rounded border border-zinc-300 px-2 py-1 dark:border-zinc-700 dark:bg-zinc-900" @change="save" />
      </label>
    </p>

    <div class="mt-4 flex flex-wrap gap-2">
      <HiButton size="sm" variant="secondary" @click="openWithSystem">Open with default app</HiButton>
      <HiButton size="sm" variant="secondary" @click="reveal">
        <FolderOpen class="size-3.5" />
        Show in Explorer
      </HiButton>
      <HiButton size="sm" variant="secondary" @click="emit('export')">
        <Download class="size-3.5" />
        Export copy
      </HiButton>
    </div>

    <div class="mt-4">
      <HiButton size="sm" variant="secondary" @click="tagOpen = !tagOpen">Tags</HiButton>
      <div v-if="tagOpen" class="mt-2 space-y-1 rounded border border-zinc-200 p-2 dark:border-zinc-800">
        <label v-for="tag in allTags" :key="tag.id" class="flex items-center gap-2 text-sm">
          <input type="checkbox" :checked="detail.file.tags.some((t) => t.id === tag.id)" @change="toggleTag(tag.id)" />
          {{ tag.name }}
        </label>
      </div>
    </div>

    <FileLinksPanel
      v-if="detail"
      :file-id="detail.file.id"
      :linked-notes="detail.linkedNotes ?? []"
      :linked-tasks="detail.linkedTasks ?? []"
      :linked-scripts="detail.linkedScripts ?? []"
      :disabled="trashMode"
      @updated="emit('linksUpdated')"
    />

    <div class="mt-6 flex flex-wrap gap-2">
      <HiButton v-if="!trashMode" size="sm" variant="danger" @click="emit('trash')">Move to trash</HiButton>
      <HiButton v-if="trashMode" size="sm" @click="emit('restore')">Restore</HiButton>
      <HiButton v-if="trashMode" size="sm" variant="danger" @click="emit('purge')">Delete permanently</HiButton>
    </div>
  </div>
  <p v-else-if="loading" class="flex flex-1 items-center justify-center text-sm text-zinc-500">Loading…</p>
</template>