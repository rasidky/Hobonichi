import { defineStore } from "pinia";
import { computed, reactive, ref } from "vue";
import * as api from "@/features/files/api/filesApi";
import { createTag as createTagApi, listTags } from "@/features/notes/api/notesApi";
import { useErrorStore } from "@/app/stores/error";
import type { Tag } from "@/shared/types/notes";
import type {
  DuplicatePolicy,
  FileDetail,
  FileSearchHit,
  FileSummary,
  FileFolder,
  ListFilesInput,
  StorageMode,
} from "@/shared/types/files";

export type FilesFilterMode =
  | "all"
  | "favorites"
  | "pinned"
  | "trash"
  | "folder"
  | "unfiled"
  | "tag"
  | "archive";

export interface FilesFilter {
  mode: FilesFilterMode;
  folderId: string | null;
  tagId: string | null;
  archiveDate: string | null;
  projectId: string | null;
}

export const useFilesStore = defineStore("files", () => {
  const errorStore = useErrorStore();
  const folders = ref<FileFolder[]>([]);
  const tags = ref<Tag[]>([]);
  const files = ref<FileSummary[]>([]);
  const filter = reactive<FilesFilter>({
    mode: "all",
    folderId: null,
    tagId: null,
    archiveDate: null,
    projectId: null,
  });
  const listLoading = ref(false);
  const initialized = ref(false);
  const totals = reactive({ all: 0, favorites: 0, trash: 0, byFolder: {} as Record<string, number> });

  const query = ref("");
  const searchHits = ref<FileSearchHit[]>([]);
  const searching = ref(false);
  const searchActive = computed(() => query.value.trim().length > 0);

  const selectedId = ref<string | null>(null);
  const detail = ref<FileDetail | null>(null);
  const detailLoading = ref(false);

  function currentListInput(): ListFilesInput {
    const mode = filter.mode;
    return {
      trash: mode === "trash",
      favorites: mode === "favorites",
      pinned: mode === "pinned",
      folderId: mode === "folder" ? (filter.folderId ?? undefined) : undefined,
      unfiled: mode === "unfiled",
      tagId: mode === "tag" ? (filter.tagId ?? undefined) : undefined,
      projectId: filter.projectId ?? undefined,
      archiveDate: mode === "archive" ? (filter.archiveDate ?? undefined) : undefined,
    };
  }

  async function loadFolders() {
    folders.value = await api.listFileFolders();
  }

  async function loadTags() {
    tags.value = await listTags();
  }

  async function loadFiles() {
    listLoading.value = true;
    try {
      files.value = await api.listFiles(currentListInput());
    } catch (err) {
      errorStore.report(err, "Loading files");
    } finally {
      listLoading.value = false;
    }
  }

  async function refreshTotals() {
    try {
      const [active, trash] = await Promise.all([api.listFiles({}), api.listFiles({ trash: true })]);
      totals.all = active.length;
      totals.favorites = active.filter((f) => f.isFavorite).length;
      totals.trash = trash.length;
      const byFolder: Record<string, number> = {};
      for (const f of active) {
        if (f.folderId) byFolder[f.folderId] = (byFolder[f.folderId] ?? 0) + 1;
      }
      totals.byFolder = byFolder;
    } catch (err) {
      errorStore.report(err, "Counting files");
    }
  }

  async function initialize() {
    if (initialized.value) return;
    initialized.value = true;
    try {
      await Promise.all([loadFolders(), loadTags(), loadFiles(), refreshTotals()]);
      await api.refreshFileReferences().catch(() => undefined);
    } catch (err) {
      errorStore.report(err, "Loading file library");
    }
  }

  let searchSeq = 0;
  async function runSearch(raw: string) {
    const text = raw.trim();
    if (!text) {
      searchHits.value = [];
      searching.value = false;
      await loadFiles();
      return;
    }
    const seq = ++searchSeq;
    searching.value = true;
    try {
      const [result, all] = await Promise.all([
        api.searchFiles(text),
        api.listFiles({ trash: filter.mode === "trash" }),
      ]);
      if (seq === searchSeq) {
        searchHits.value = result.hits;
        files.value = all;
      }
    } catch (err) {
      if (seq === searchSeq) {
        searchHits.value = [];
        errorStore.report(err, "Searching files");
      }
    } finally {
      if (seq === searchSeq) searching.value = false;
    }
  }

  function setQuery(text: string) {
    query.value = text;
  }

  async function selectFile(id: string | null) {
    selectedId.value = id;
    detail.value = null;
    if (!id) return;
    detailLoading.value = true;
    try {
      detail.value = await api.getFile(id);
    } catch (err) {
      errorStore.report(err, "Opening file");
      await loadFiles();
    } finally {
      detailLoading.value = false;
    }
  }

  async function refreshAfterMutation() {
    await Promise.all([loadFiles(), loadTags(), loadFolders(), refreshTotals()]);
    if (selectedId.value) {
      const id = selectedId.value;
      detail.value = await api.getFile(id).catch(() => null);
    }
  }

  async function setFilter(next: Partial<FilesFilter & { mode: FilesFilterMode }>) {
    if (next.mode !== undefined) filter.mode = next.mode;
    if (next.folderId !== undefined) filter.folderId = next.folderId;
    if (next.tagId !== undefined) filter.tagId = next.tagId;
    if (next.archiveDate !== undefined) filter.archiveDate = next.archiveDate;
    if (next.projectId !== undefined) filter.projectId = next.projectId;
    await loadFiles();
    if (searchActive.value) await runSearch(query.value);
  }

  async function importPaths(
    paths: string[],
    options: {
      storageMode: StorageMode;
      onDuplicate: DuplicatePolicy;
      folderId?: string | null;
      archiveDate?: string;
      linkAsNote?: boolean;
      linkAsSql?: boolean;
    },
  ) {
    try {
      const result = await api.importFiles({
        paths,
        storageMode: options.storageMode,
        folderId: options.folderId ?? undefined,
        archiveDate: options.archiveDate,
        onDuplicate: options.onDuplicate,
        linkAsNote: options.linkAsNote,
        linkAsSql: options.linkAsSql,
      });
      if (result.failed.length > 0) {
        errorStore.report(
          `${result.items.length} imported, ${result.failed.length} failed: ${result.failed[0].message}`,
          "Importing files",
        );
      }
      const linked = result.items.filter((i) => i.message && i.skipped);
      if (linked.length > 0 && result.failed.length === 0) {
        errorStore.report(linked[0].message ?? "Import completed with duplicates skipped", "Import");
      }
      await refreshAfterMutation();
      const firstNew = result.items.find((i) => i.file && !i.skipped)?.file;
      if (firstNew) await selectFile(firstNew.id);
      return result;
    } catch (err) {
      errorStore.report(err, "Importing files");
      return null;
    }
  }

  async function importDirectoryPath(
    directory: string,
    options: { storageMode: StorageMode; onDuplicate: DuplicatePolicy; folderId?: string | null },
  ) {
    try {
      const result = await api.importDirectory({
        directory,
        storageMode: options.storageMode,
        folderId: options.folderId ?? undefined,
        onDuplicate: options.onDuplicate,
      });
      await refreshAfterMutation();
      return result;
    } catch (err) {
      errorStore.report(err, "Importing folder");
      return null;
    }
  }

  async function updateMetadata(input: {
    id: string;
    displayName?: string;
    description?: string;
    folderId?: string | null;
    projectId?: string | null;
    archiveDate?: string | null;
    reportingDate?: string | null;
  }) {
    try {
      const summary = await api.updateFile(input);
      const idx = files.value.findIndex((f) => f.id === summary.id);
      if (idx >= 0) files.value[idx] = summary;
      if (detail.value?.file.id === summary.id) {
        detail.value = { ...detail.value, file: summary };
      }
      return summary;
    } catch (err) {
      errorStore.report(err, "Saving file metadata");
      return null;
    }
  }

  async function createFolder(name: string, parentId: string | null = null) {
    try {
      await api.createFileFolder({ name, parentId });
      await loadFolders();
    } catch (err) {
      errorStore.report(err, "Creating folder");
    }
  }

  async function renameFolder(id: string, name: string) {
    try {
      await api.renameFileFolder({ id, name });
      await loadFolders();
    } catch (err) {
      errorStore.report(err, "Renaming folder");
    }
  }

  async function deleteFolder(id: string) {
    try {
      await api.deleteFileFolder(id);
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Deleting folder");
    }
  }

  async function createTag(name: string) {
    try {
      const tag = await createTagApi({ name });
      await loadTags();
      return tag;
    } catch (err) {
      errorStore.report(err, "Creating tag");
      return null;
    }
  }

  async function toggleFavorite(id: string) {
    const summary = files.value.find((f) => f.id === id) ?? detail.value?.file;
    if (!summary) return;
    await api.setFileFavorite(id, !summary.isFavorite);
    await refreshAfterMutation();
  }

  async function trash(id: string) {
    await api.trashFile(id);
    if (selectedId.value === id) {
      selectedId.value = null;
      detail.value = null;
    }
    await refreshAfterMutation();
  }

  async function restore(id: string) {
    await api.restoreFile(id);
    await refreshAfterMutation();
  }

  async function purge(id: string) {
    await api.purgeFile(id);
    if (selectedId.value === id) {
      selectedId.value = null;
      detail.value = null;
    }
    await refreshAfterMutation();
  }

  return {
    folders,
    tags,
    files,
    filter,
    listLoading,
    totals,
    query,
    setQuery,
    searchHits,
    searching,
    searchActive,
    selectedId,
    detail,
    detailLoading,
    initialize,
    runSearch,
    selectFile,
    setFilter,
    importPaths,
    importDirectoryPath,
    updateMetadata,
    createFolder,
    renameFolder,
    deleteFolder,
    createTag,
    toggleFavorite,
    trash,
    restore,
    purge,
    refreshAfterMutation,
  };
});