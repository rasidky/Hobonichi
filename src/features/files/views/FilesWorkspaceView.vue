<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  Archive,
  FilePlus2,
  FolderInput,
  FolderOutput,
  LayoutGrid,
  List,
  Search,
  Star,
  Trash2,
  X,
} from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useFilesStore } from "@/features/files/stores/filesStore";
import FileFolderTree from "@/features/files/components/FileFolderTree.vue";
import FileList from "@/features/files/components/FileList.vue";
import FileDetailPanel from "@/features/files/components/FileDetailPanel.vue";
import FilePreviewPane from "@/features/files/components/FilePreviewPane.vue";
import NameDialog from "@/features/notes/components/NameDialog.vue";
import ConfirmDialog from "@/features/notes/components/ConfirmDialog.vue";
import { usePanelWidth } from "@/features/notes/composables/usePanelWidth";
import type { DuplicatePolicy, FileFolder, StorageMode } from "@/shared/types/files";
import * as filesApi from "@/features/files/api/filesApi";

const store = useFilesStore();
const route = useRoute();
const {
  folders,
  tags,
  files,
  filter,
  listLoading,
  totals,
  query,
  searchHits,
  searching,
  selectedId,
  detail,
  detailLoading,
} = storeToRefs(store);

const sidebarPanel = usePanelWidth("hobonichi.files.width.sidebar", 240, 180, 380);
const listPanel = usePanelWidth("hobonichi.files.width.list", 380, 260, 560);
const gridView = ref(localStorage.getItem("hobonichi.files.grid") === "true");
const bulkSelected = ref(new Set<string>());

const importMode = ref<StorageMode>("managed");
const duplicatePolicy = ref<DuplicatePolicy>("skip");
const importArchiveDate = ref("");
const linkAsNote = ref(false);
const linkAsSql = ref(false);

const trashMode = computed(() => filter.value.mode === "trash");
const counts = computed(() => ({
  all: totals.value.all,
  favorites: totals.value.favorites,
  trash: totals.value.trash,
}));
const folderCounts = computed(() => totals.value.byFolder);

const nameDialog = reactive({ open: false, targetId: null as string | null, rename: false });
const confirmDialog = reactive({
  open: false,
  title: "",
  message: "",
  danger: false,
  action: null as (() => Promise<unknown>) | null,
});

let searchTimer: ReturnType<typeof setTimeout> | null = null;
watch(query, (value) => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => void store.runSearch(value), 180);
});
watch(gridView, (v) => localStorage.setItem("hobonichi.files.grid", v ? "true" : "false"));

function toggleBulk(id: string) {
  const next = new Set(bulkSelected.value);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  bulkSelected.value = next;
}

async function importFilesDialog() {
  const picked = await open({ multiple: true });
  if (!picked) return;
  const paths = Array.isArray(picked) ? picked : [picked];
  await store.importPaths(paths, {
    storageMode: importMode.value,
    onDuplicate: duplicatePolicy.value,
    archiveDate: importArchiveDate.value || undefined,
    folderId: filter.value.mode === "folder" ? filter.value.folderId : null,
    linkAsNote: linkAsNote.value,
    linkAsSql: linkAsSql.value,
  });
}

async function importFolderDialog() {
  const dir = await open({ directory: true, multiple: false });
  if (!dir || Array.isArray(dir)) return;
  await store.importDirectoryPath(dir, {
    storageMode: importMode.value,
    onDuplicate: duplicatePolicy.value,
    folderId: filter.value.mode === "folder" ? filter.value.folderId : null,
  });
}

async function exportSelected() {
  const ids = bulkSelected.value.size > 0 ? [...bulkSelected.value] : files.value.map((f) => f.id);
  if (ids.length === 0) return;
  const target = await open({ directory: true });
  if (!target || Array.isArray(target)) return;
  await filesApi.exportFiles(ids, target);
}

async function exportOne() {
  if (!detail.value) return;
  const path = await save({
    defaultPath: detail.value.file.originalFilename,
    title: "Export file",
  });
  if (!path) return;
  await filesApi.exportFile(detail.value.file.id, path);
}

function onSaveMeta(payload: {
  displayName: string;
  description: string;
  archiveDate: string;
  reportingDate: string;
}) {
  if (!detail.value) return;
  void store.updateMetadata({
    id: detail.value.file.id,
    displayName: payload.displayName,
    description: payload.description,
    archiveDate: payload.archiveDate || null,
    reportingDate: payload.reportingDate || null,
  });
}

function openConfirm(opts: {
  title: string;
  message: string;
  danger?: boolean;
  action: () => Promise<unknown>;
}) {
  confirmDialog.title = opts.title;
  confirmDialog.message = opts.message;
  confirmDialog.danger = opts.danger ?? false;
  confirmDialog.action = opts.action;
  confirmDialog.open = true;
}

onMounted(() => {
  void store.initialize().then(() => {
    const file = route.query.file;
    if (typeof file === "string") void store.selectFile(file);
  });
});
</script>

<template>
  <div class="flex h-full min-h-0 bg-[#F4F0E6] dark:bg-zinc-950">
    <aside
      class="relative flex shrink-0 flex-col border-r border-zinc-200 bg-[#F4F0E6]/80 dark:border-zinc-800 dark:bg-zinc-900/50"
      :style="{ width: `${sidebarPanel.width.value}px` }"
    >
      <div class="border-b border-zinc-200 px-3 py-2 text-xs font-semibold uppercase tracking-wide text-[#243129] dark:border-zinc-800 dark:text-zinc-300">
        File library
      </div>
      <div class="flex-1 space-y-3 overflow-y-auto px-2 py-2 text-sm">
        <button
          v-for="item in [
            { mode: 'all', label: 'All files', count: counts.all },
            { mode: 'favorites', label: 'Favorites', count: counts.favorites },
            { mode: 'trash', label: 'Trash', count: counts.trash },
          ]"
          :key="item.mode"
          type="button"
          class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left"
          :class="filter.mode === item.mode ? 'bg-[#D9DFC7] font-medium text-[#243129] dark:bg-zinc-800 dark:text-zinc-100' : 'text-zinc-600'"
          @click="store.setFilter({ mode: item.mode as 'all', folderId: null, tagId: null, archiveDate: null })"
        >
          <Star v-if="item.mode === 'favorites'" class="size-4" />
          <Trash2 v-else-if="item.mode === 'trash'" class="size-4" />
          <Archive v-else class="size-4" />
          <span class="flex-1">{{ item.label }}</span>
          <span class="font-mono text-[10px]">{{ item.count }}</span>
        </button>

        <section>
          <header class="mb-1 flex items-center justify-between px-1 text-[11px] font-semibold uppercase text-zinc-500">
            Collections
            <button
              type="button"
              class="rounded p-0.5 hover:bg-zinc-200"
              @click="nameDialog.open = true; nameDialog.rename = false; nameDialog.targetId = null"
            >
              <FilePlus2 class="size-3.5" />
            </button>
          </header>
          <button
            type="button"
            class="mb-1 w-full rounded-md px-2 py-1.5 text-left"
            :class="filter.mode === 'unfiled' ? 'bg-[#D9DFC7] dark:bg-zinc-800' : ''"
            @click="store.setFilter({ mode: 'unfiled', folderId: null })"
          >
            Unfiled
          </button>
          <FileFolderTree
            :folders="folders"
            :counts="folderCounts"
            :active-folder-id="filter.folderId"
            :active-mode="filter.mode"
            @select="(id) => store.setFilter({ mode: 'folder', folderId: id })"
            @create-subfolder="(id) => { nameDialog.targetId = id; nameDialog.open = true }"
            @rename="(f: FileFolder) => { nameDialog.targetId = f.id; nameDialog.rename = true; nameDialog.open = true }"
            @remove="(f) => openConfirm({ title: `Delete “${f.name}”?`, message: 'Files move to Unfiled.', danger: true, action: () => store.deleteFolder(f.id) })"
          />
        </section>

        <section>
          <label class="text-[11px] font-semibold uppercase text-zinc-500">Archive date</label>
          <input
            v-model="importArchiveDate"
            type="date"
            class="mt-1 w-full rounded border border-zinc-300 px-2 py-1 text-xs dark:border-zinc-700 dark:bg-zinc-900"
          />
          <button
            type="button"
            class="mt-1 w-full rounded-md px-2 py-1 text-left text-xs"
            :class="filter.mode === 'archive' && filter.archiveDate === importArchiveDate && importArchiveDate ? 'bg-[#D9DFC7] dark:bg-zinc-800' : 'text-zinc-600'"
            :disabled="!importArchiveDate"
            @click="store.setFilter({ mode: 'archive', archiveDate: importArchiveDate })"
          >
            Filter by this date
          </button>
        </section>
      </div>
      <div class="absolute -right-1 top-0 h-full w-2 cursor-col-resize" @mousedown.prevent="sidebarPanel.startDrag" />
    </aside>

    <section
      class="relative flex shrink-0 flex-col border-r border-zinc-200 dark:border-zinc-800"
      :style="{ width: `${listPanel.width.value}px` }"
    >
      <header class="space-y-2 border-b border-zinc-200 p-2 dark:border-zinc-800">
        <div class="relative">
          <Search class="absolute left-2 top-1/2 size-3.5 -translate-y-1/2 text-zinc-400" />
          <input v-model="query" type="search" placeholder="Search files…" class="h-8 w-full rounded-md border pl-8 pr-8 text-sm dark:border-zinc-700 dark:bg-zinc-900" />
          <button v-if="query" type="button" class="absolute right-1 top-1/2 -translate-y-1/2" @click="query = ''"><X class="size-3.5" /></button>
        </div>
        <div class="flex flex-wrap items-center gap-2 text-xs">
          <select v-model="importMode" class="rounded border px-1 py-0.5 dark:border-zinc-700 dark:bg-zinc-900">
            <option value="managed">Managed copy</option>
            <option value="referenced">Reference only</option>
          </select>
          <select v-model="duplicatePolicy" class="rounded border px-1 py-0.5 dark:border-zinc-700 dark:bg-zinc-900">
            <option value="skip">Duplicates: skip</option>
            <option value="link">Duplicates: link existing</option>
            <option value="keep_both">Duplicates: keep both</option>
          </select>
          <label class="flex items-center gap-1"><input v-model="linkAsNote" type="checkbox" /> Notes (.md)</label>
          <label class="flex items-center gap-1"><input v-model="linkAsSql" type="checkbox" /> SQL (.sql)</label>
        </div>
        <div class="flex gap-1">
          <button type="button" class="rounded p-1.5 hover:bg-zinc-200 dark:hover:bg-zinc-800" title="Import files" @click="importFilesDialog">
            <FolderInput class="size-4" />
          </button>
          <button type="button" class="rounded p-1.5 hover:bg-zinc-200 dark:hover:bg-zinc-800" title="Import folder" @click="importFolderDialog">
            <Archive class="size-4" />
          </button>
          <button type="button" class="rounded p-1.5 hover:bg-zinc-200 dark:hover:bg-zinc-800" title="Export" @click="exportSelected">
            <FolderOutput class="size-4" />
          </button>
          <button type="button" class="ml-auto rounded p-1.5" :class="gridView ? 'bg-zinc-200 dark:bg-zinc-800' : ''" @click="gridView = !gridView">
            <LayoutGrid v-if="gridView" class="size-4" />
            <List v-else class="size-4" />
          </button>
        </div>
      </header>
      <FileList
        class="min-h-0 flex-1"
        :files="files"
        :loading="listLoading"
        :selected-id="selectedId"
        :selected-ids="bulkSelected"
        :search-hits="searchHits"
        :search-query="query"
        :searching="searching"
        :trash-mode="trashMode"
        :grid="gridView"
        @select="(id) => store.selectFile(id)"
        @toggle-select="toggleBulk"
        @toggle-favorite="(id) => store.toggleFavorite(id)"
      />
      <div class="absolute -right-1 top-0 h-full w-2 cursor-col-resize" @mousedown.prevent="listPanel.startDrag" />
    </section>

    <main class="flex min-w-0 flex-1 flex-col">
      <FilePreviewPane
        class="max-h-[45vh] shrink-0"
        :file-id="selectedId"
        :size-bytes="detail?.file.sizeBytes ?? null"
        :extension="detail?.file.fileExtension ?? ''"
        :trash-mode="trashMode"
      />
      <FileDetailPanel
        class="min-h-0 flex-1"
        :detail="detail"
        :loading="detailLoading"
        :all-tags="tags"
        :trash-mode="trashMode"
        @save="onSaveMeta"
        @toggle-favorite="() => detail && store.toggleFavorite(detail.file.id)"
        @set-tags="(ids) => detail && filesApi.setFileTags(detail.file.id, ids).then(() => store.refreshAfterMutation())"
        @links-updated="() => store.refreshAfterMutation()"
        @export="exportOne"
        @trash="() => detail && store.trash(detail.file.id)"
        @restore="() => detail && store.restore(detail.file.id)"
        @purge="() => detail && openConfirm({ title: 'Delete permanently?', message: 'Managed copies are removed from disk.', danger: true, action: () => store.purge(detail!.file.id) })"
      />
    </main>

    <NameDialog
      v-model="nameDialog.open"
      :title="nameDialog.rename ? 'Rename collection' : 'New collection'"
      label="Name"
      :initial="nameDialog.rename ? folders.find((f) => f.id === nameDialog.targetId)?.name : ''"
      @confirm="(v) => {
        if (nameDialog.rename && nameDialog.targetId) void store.renameFolder(nameDialog.targetId, v);
        else void store.createFolder(v, nameDialog.targetId);
      }"
    />
    <ConfirmDialog
      v-model="confirmDialog.open"
      :title="confirmDialog.title"
      :message="confirmDialog.message"
      :danger="confirmDialog.danger"
      @confirm="async () => { if (confirmDialog.action) await confirmDialog.action() }"
    />
  </div>
</template>