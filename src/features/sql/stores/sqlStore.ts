import { defineStore } from "pinia";
import { computed, reactive, ref } from "vue";
import * as api from "@/features/sql/api/sqlApi";
import { createTag as createTagApi, listTags as listTagsApi } from "@/features/notes/api/notesApi";
import { asCommandError, errorMessage } from "@/features/notes/utils/errors";
import { useErrorStore } from "@/app/stores/error";
import type { Tag } from "@/shared/types/notes";
import type {
  ScriptDetail,
  ScriptSummary,
  SqlFolder,
  SqlSearchHit,
  SqlDialect,
} from "@/shared/types/sql";

export type SqlFilterMode =
  | "all"
  | "favorites"
  | "trash"
  | "archived"
  | "folder"
  | "unfiled"
  | "tag"
  | "dialect";

export type SaveState = "idle" | "saved" | "dirty" | "saving" | "error" | "conflict";

export interface SqlFilter {
  mode: SqlFilterMode;
  folderId: string | null;
  tagId: string | null;
  dialect: SqlDialect | null;
}

export const SQL_AUTOSAVE_DELAY_MS = 1000;

export const useSqlStore = defineStore("sql", () => {
  const errorStore = useErrorStore();

  const folders = ref<SqlFolder[]>([]);
  const tags = ref<Tag[]>([]);
  const scripts = ref<ScriptSummary[]>([]);
  const filter = reactive<SqlFilter>({
    mode: "all",
    folderId: null,
    tagId: null,
    dialect: null,
  });

  const listLoading = ref(false);
  const initialized = ref(false);
  const totals = reactive({
    all: 0,
    favorites: 0,
    trash: 0,
    archived: 0,
    byFolder: {} as Record<string, number>,
  });

  const query = ref("");
  const searchHits = ref<SqlSearchHit[]>([]);
  const searching = ref(false);
  const searchActive = computed(() => query.value.trim().length > 0);

  const openTabIds = ref<string[]>([]);
  const selectedId = ref<string | null>(null);
  const tabDirty = reactive<Record<string, boolean>>({});

  const detail = ref<ScriptDetail | null>(null);
  const detailLoading = ref(false);
  const draft = reactive({
    title: "",
    body: "",
    description: "",
    dialect: "generic" as string,
    dbVersion: "" as string,
  });
  let savedTitle = "";
  let savedBody = "";
  let savedDescription = "";
  let savedDialect = "generic";
  let savedDbVersion = "";
  let savedHash = "";

  const saveState = ref<SaveState>("idle");
  const saveError = ref<string | null>(null);
  const lastSavedAt = ref<number | null>(null);
  const externalNotice = ref(false);

  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let inflightSave: Promise<boolean> | null = null;
  let editVersion = 0;

  const activeScript = computed(() => detail.value?.script ?? null);
  const isDirty = computed(() => {
    if (!detail.value) return false;
    return (
      draft.title !== savedTitle ||
      draft.body !== savedBody ||
      draft.description !== savedDescription ||
      draft.dialect !== savedDialect ||
      draft.dbVersion !== savedDbVersion
    );
  });

  function tabTitle(id: string) {
    if (detail.value?.script.id === id) return draft.title || "Untitled script";
    const summary = scripts.value.find((s) => s.id === id);
    return summary?.title || "Untitled script";
  }

  function clearSaveTimer() {
    if (saveTimer !== null) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
  }

  function patchSummary(summary: ScriptSummary) {
    const index = scripts.value.findIndex((s) => s.id === summary.id);
    if (index >= 0) scripts.value[index] = summary;
  }

  function currentListInput() {
    const mode = filter.mode;
    return {
      trash: mode === "trash",
      archived: mode === "archived",
      favorites: mode === "favorites",
      folderId: mode === "folder" ? (filter.folderId ?? undefined) : undefined,
      unfiled: mode === "unfiled",
      tagId: mode === "tag" ? (filter.tagId ?? undefined) : undefined,
      dialect: mode === "dialect" ? (filter.dialect ?? undefined) : undefined,
    };
  }

  async function loadFolders() {
    folders.value = await api.listSqlFolders();
  }

  async function loadTags() {
    tags.value = await listTagsApi();
  }

  async function loadScripts() {
    listLoading.value = true;
    try {
      scripts.value = await api.listScripts(currentListInput());
    } catch (err) {
      errorStore.report(err, "Loading SQL scripts");
    } finally {
      listLoading.value = false;
    }
  }

  async function refreshTotals() {
    try {
      const [active, trash, archived] = await Promise.all([
        api.listScripts({}),
        api.listScripts({ trash: true }),
        api.listScripts({ archived: true }),
      ]);
      totals.all = active.length;
      totals.favorites = active.filter((s) => s.isFavorite).length;
      totals.trash = trash.length;
      totals.archived = archived.length;
      const byFolder: Record<string, number> = {};
      for (const script of active) {
        if (script.folderId) byFolder[script.folderId] = (byFolder[script.folderId] ?? 0) + 1;
      }
      totals.byFolder = byFolder;
    } catch (err) {
      errorStore.report(err, "Counting SQL scripts");
    }
  }

  async function initialize() {
    if (initialized.value) return;
    initialized.value = true;
    try {
      await Promise.all([loadFolders(), loadTags(), loadScripts(), refreshTotals()]);
    } catch (err) {
      errorStore.report(err, "Loading SQL workspace");
    }
  }

  let searchSeq = 0;
  async function runSearch(raw: string) {
    const text = raw.trim();
    if (!text) {
      searchHits.value = [];
      searching.value = false;
      await loadScripts();
      return;
    }
    const seq = ++searchSeq;
    searching.value = true;
    try {
      const [result, all] = await Promise.all([
        api.searchScripts(text),
        api.listScripts({ trash: filter.mode === "trash" }),
      ]);
      if (seq === searchSeq) {
        searchHits.value = result.hits;
        scripts.value = all;
      }
    } catch (err) {
      if (seq === searchSeq) {
        searchHits.value = [];
        errorStore.report(err, "Searching SQL scripts");
      }
    } finally {
      if (seq === searchSeq) searching.value = false;
    }
  }

  function setQuery(text: string) {
    query.value = text;
  }

  function scheduleSave() {
    clearSaveTimer();
    saveState.value = "dirty";
    if (selectedId.value) tabDirty[selectedId.value] = true;
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void saveNow(false);
    }, SQL_AUTOSAVE_DELAY_MS);
  }

  async function saveNow(force: boolean): Promise<boolean> {
    clearSaveTimer();
    if (inflightSave) {
      const ok = await inflightSave;
      if (!ok) return false;
      if (!isDirty.value) return true;
    }
    const current = detail.value;
    if (!current) return true;
    if (!force && !isDirty.value) {
      if (saveState.value === "dirty") saveState.value = "saved";
      return true;
    }
    if (!force && saveState.value === "conflict") return false;

    const scriptId = current.script.id;
    const versionAtStart = editVersion;
    const payload = {
      id: scriptId,
      title: draft.title,
      body: draft.body,
      description: draft.description,
      dialect: draft.dialect,
      dbVersion: draft.dbVersion.trim() || null,
      baseHash: savedHash,
      force,
    };

    saveState.value = "saving";
    saveError.value = null;

    const run = (async (): Promise<boolean> => {
      try {
        const result = await api.saveScript(payload);
        if (detail.value?.script.id !== scriptId) return true;

        savedTitle = draft.title;
        savedBody = draft.body;
        savedDescription = draft.description;
        savedDialect = draft.dialect;
        savedDbVersion = draft.dbVersion;
        savedHash = result.contentHash;
        detail.value = result;
        patchSummary(result.script);
        lastSavedAt.value = Date.now();
        externalNotice.value = false;
        tabDirty[scriptId] = false;

        if (editVersion !== versionAtStart) {
          saveState.value = "dirty";
          tabDirty[scriptId] = true;
          scheduleSave();
        } else {
          saveState.value = "saved";
          saveError.value = null;
        }
        return true;
      } catch (err) {
        if (detail.value?.script.id !== scriptId) return true;
        const commandErr = asCommandError(err);
        if (commandErr?.code === "external_change" && !force) {
          saveState.value = "conflict";
          saveError.value =
            "This script was changed on disk since it was opened. Choose which version to keep.";
          return false;
        }
        if (commandErr?.code === "not_found") {
          saveState.value = "conflict";
          saveError.value = "This script was deleted. Reload the script list.";
          return false;
        }
        saveState.value = "error";
        saveError.value = errorMessage(err);
        return false;
      }
    })();

    inflightSave = run;
    try {
      return await run;
    } finally {
      if (inflightSave === run) inflightSave = null;
    }
  }

  async function flush(): Promise<boolean> {
    clearSaveTimer();
    if (!detail.value) return true;
    if (!isDirty.value) return true;
    return saveNow(false);
  }

  function setDraftField<K extends keyof typeof draft>(key: K, value: (typeof draft)[K]) {
    if (draft[key] === value) return;
    draft[key] = value;
    editVersion++;
    scheduleSave();
  }

  function setDraftTitle(title: string) {
    setDraftField("title", title);
  }
  function setDraftBody(body: string) {
    setDraftField("body", body);
  }
  function setDraftDescription(description: string) {
    setDraftField("description", description);
  }
  function setDraftDialect(dialect: string) {
    setDraftField("dialect", dialect);
  }
  function setDraftDbVersion(dbVersion: string) {
    setDraftField("dbVersion", dbVersion);
  }

  async function reloadActive() {
    const id = detail.value?.script.id;
    if (!id) return;
    clearSaveTimer();
    detailLoading.value = true;
    try {
      const fresh = await api.getScript(id);
      acceptDetail(fresh, true);
    } catch (err) {
      errorStore.report(err, "Reloading script");
    } finally {
      detailLoading.value = false;
    }
  }

  async function overwriteWithDraft() {
    if (!detail.value) return;
    saveState.value = "dirty";
    await saveNow(true);
  }

  function acceptDetail(fresh: ScriptDetail, keepNotice: boolean) {
    detail.value = fresh;
    draft.title = fresh.script.title;
    draft.body = fresh.body;
    draft.description = fresh.script.description;
    draft.dialect = fresh.script.dialect;
    draft.dbVersion = fresh.script.dbVersion ?? "";
    savedTitle = draft.title;
    savedBody = draft.body;
    savedDescription = draft.description;
    savedDialect = draft.dialect;
    savedDbVersion = draft.dbVersion;
    savedHash = fresh.contentHash;
    editVersion++;
    saveState.value = "saved";
    saveError.value = null;
    externalNotice.value = keepNotice ? fresh.externalChange : false;
    lastSavedAt.value = null;
    tabDirty[fresh.script.id] = false;
  }

  function ensureTab(id: string) {
    if (!openTabIds.value.includes(id)) openTabIds.value = [...openTabIds.value, id];
  }

  async function openScript(id: string) {
    if (id === selectedId.value && detail.value) return;
    if (selectedId.value && detail.value && detail.value.script.id !== id) {
      const canLeave = await flush();
      if (!canLeave) {
        if (saveState.value === "conflict" || saveState.value === "error") return;
      }
    }
    ensureTab(id);
    selectedId.value = id;
    detail.value = null;
    externalNotice.value = false;
    saveError.value = null;
    clearSaveTimer();
    detailLoading.value = true;
    try {
      const fresh = await api.getScript(id);
      if (selectedId.value !== id) return;
      acceptDetail(fresh, true);
    } catch (err) {
      detail.value = null;
      errorStore.report(err, "Opening script");
      await loadScripts().catch(() => undefined);
    } finally {
      detailLoading.value = false;
    }
  }

  async function closeEditor() {
    const canLeave = await flush();
    if (!canLeave && (saveState.value === "conflict" || saveState.value === "error")) return false;
    selectedId.value = null;
    detail.value = null;
    saveState.value = "idle";
    return true;
  }

  async function closeTab(id: string) {
    if (selectedId.value === id) {
      const canLeave = await flush();
      if (!canLeave && (saveState.value === "conflict" || saveState.value === "error")) return;
    }
    openTabIds.value = openTabIds.value.filter((tabId) => tabId !== id);
    delete tabDirty[id];
    if (selectedId.value === id) {
      const next = openTabIds.value[openTabIds.value.length - 1] ?? null;
      selectedId.value = null;
      detail.value = null;
      saveState.value = "idle";
      if (next) await openScript(next);
    }
  }

  async function refreshAfterMutation() {
    await Promise.all([loadScripts(), loadTags(), loadFolders(), refreshTotals()]);
  }

  async function createScript(options?: {
    title?: string;
    body?: string;
    folderId?: string | null;
    dialect?: string;
  }) {
    const canLeave = await flush();
    if (!canLeave) return null;

    let folderId: string | null | undefined = options?.folderId;
    if (folderId === undefined) {
      if (filter.mode === "folder") folderId = filter.folderId;
      else folderId = null;
    }

    try {
      const created = await api.createScript({
        title: options?.title,
        body: options?.body,
        folderId: folderId ?? undefined,
        dialect: options?.dialect,
      });
      if (filter.mode === "trash" || filter.mode === "favorites" || filter.mode === "tag") {
        filter.mode = folderId ? "folder" : "all";
        filter.tagId = null;
      }
      query.value = "";
      await refreshAfterMutation();
      ensureTab(created.script.id);
      selectedId.value = created.script.id;
      acceptDetail(created, false);
      return created;
    } catch (err) {
      errorStore.report(err, "Creating script");
      return null;
    }
  }

  async function toggleFavorite(id: string) {
    const summary =
      detail.value?.script.id === id ? detail.value.script : scripts.value.find((s) => s.id === id);
    if (!summary) return;
    try {
      const updated = await api.setScriptFlags({ id, isFavorite: !summary.isFavorite });
      patchSummary(updated);
      if (detail.value?.script.id === id) {
        detail.value = { ...detail.value, script: updated };
      }
      await refreshTotals();
    } catch (err) {
      errorStore.report(err, "Updating favorite");
    }
  }

  async function moveScriptTo(folderId: string | null) {
    if (!detail.value) return;
    try {
      const updated = await api.moveScript({ id: detail.value.script.id, folderId });
      patchSummary(updated);
      detail.value = { ...detail.value, script: updated };
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Moving script");
    }
  }

  async function setScriptTags(scriptId: string, tagIds: string[]) {
    try {
      const updated = await api.setScriptTags({ scriptId, tagIds });
      patchSummary(updated);
      if (detail.value?.script.id === scriptId) {
        detail.value = { ...detail.value, script: updated };
      }
      await loadTags();
    } catch (err) {
      errorStore.report(err, "Updating tags");
    }
  }

  async function trashScript(id: string) {
    try {
      await flush();
      await api.trashScript(id);
      openTabIds.value = openTabIds.value.filter((tabId) => tabId !== id);
      delete tabDirty[id];
      if (selectedId.value === id) {
        selectedId.value = null;
        detail.value = null;
        saveState.value = "idle";
      }
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Moving script to trash");
    }
  }

  async function restoreScript(id: string) {
    try {
      await api.restoreScript(id);
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Restoring script");
    }
  }

  async function purgeScript(id: string) {
    try {
      await api.purgeScript(id);
      openTabIds.value = openTabIds.value.filter((tabId) => tabId !== id);
      if (selectedId.value === id) {
        selectedId.value = null;
        detail.value = null;
      }
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Deleting script");
    }
  }

  async function unarchiveScript(id: string) {
    try {
      const updated = await api.unarchiveScript(id);
      patchSummary(updated);
      if (detail.value?.script.id === id) {
        detail.value = { ...detail.value, script: updated };
      }
      await refreshAfterMutation();
    } catch (err) {
      errorStore.report(err, "Restoring from archive");
    }
  }

  async function archiveDaily() {
    try {
      const result = await api.archiveDailyScripts();
      if (result.archivedScriptIds.length === 0) {
        errorStore.report("No scripts were updated today to archive.", "Daily archive");
        return result;
      }
      await refreshAfterMutation();
      return result;
    } catch (err) {
      errorStore.report(err, "Daily archive");
      return null;
    }
  }

  async function reloadDetailLinks() {
    const id = detail.value?.script.id;
    if (!id) return;
    try {
      const fresh = await api.getScript(id);
      if (detail.value?.script.id === id) {
        detail.value = fresh;
        acceptDetail(fresh, externalNotice.value);
      }
    } catch (err) {
      errorStore.report(err, "Refreshing script");
    }
  }

  async function duplicateScript(id: string) {
    try {
      await flush();
      const copy = await api.duplicateScript(id);
      await refreshAfterMutation();
      ensureTab(copy.script.id);
      selectedId.value = copy.script.id;
      acceptDetail(copy, false);
      return copy;
    } catch (err) {
      errorStore.report(err, "Duplicating script");
      return null;
    }
  }

  async function setFilter(next: Partial<SqlFilter>) {
    await flush();
    if (next.mode !== undefined) filter.mode = next.mode;
    if (next.folderId !== undefined) filter.folderId = next.folderId;
    if (next.tagId !== undefined) filter.tagId = next.tagId;
    if (next.dialect !== undefined) filter.dialect = next.dialect;
    if (filter.mode !== "folder") filter.folderId = filter.folderId ?? null;
    if (filter.mode !== "tag") filter.tagId = filter.tagId ?? null;
    if (filter.mode !== "dialect") filter.dialect = filter.dialect ?? null;
    await loadScripts();
    if (searchActive.value) await runSearch(query.value);
  }

  async function createFolder(name: string, parentId: string | null = null) {
    try {
      const folder = await api.createSqlFolder({ name, parentId });
      await loadFolders();
      return folder;
    } catch (err) {
      errorStore.report(err, "Creating folder");
      return null;
    }
  }

  async function renameFolder(id: string, name: string) {
    try {
      await api.renameSqlFolder({ id, name });
      await loadFolders();
    } catch (err) {
      errorStore.report(err, "Renaming folder");
    }
  }

  async function deleteFolder(id: string) {
    try {
      await api.deleteSqlFolder(id);
      if (filter.mode === "folder" && filter.folderId === id) {
        filter.mode = "all";
        filter.folderId = null;
      }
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

  async function importFiles(files: string[]) {
    if (files.length === 0) return { imported: 0, failed: 0 };
    try {
      const result = await api.importSqlFiles(files);
      await refreshAfterMutation();
      if (result.failed.length > 0) {
        errorStore.report(
          `${result.imported.length} imported, ${result.failed.length} failed: ${result.failed[0].message}`,
          "Importing SQL",
        );
      }
      if (result.imported.length > 0) {
        const first = result.imported[0];
        if (filter.mode === "trash") await setFilter({ mode: "all" });
        await openScript(first.id);
      }
      return { imported: result.imported.length, failed: result.failed.length };
    } catch (err) {
      errorStore.report(err, "Importing SQL");
      return { imported: 0, failed: files.length };
    }
  }

  async function exportScriptTo(id: string, destinationPath: string) {
    try {
      await flush();
      return await api.exportScript(id, destinationPath);
    } catch (err) {
      errorStore.report(err, "Exporting script");
      return null;
    }
  }

  async function exportScriptsTo(ids: string[], destinationDir: string) {
    try {
      await flush();
      const result = await api.exportScripts(ids, destinationDir);
      if (result.failed.length > 0) {
        errorStore.report(
          `${result.exported} exported, ${result.failed.length} failed: ${result.failed[0].message}`,
          "Exporting SQL",
        );
      }
      return result;
    } catch (err) {
      errorStore.report(err, "Exporting SQL");
      return null;
    }
  }

  function dismissExternalNotice() {
    externalNotice.value = false;
  }

  return {
    folders,
    tags,
    scripts,
    filter,
    listLoading,
    initialized,
    totals,
    query,
    setQuery,
    searchHits,
    searching,
    searchActive,
    openTabIds,
    tabDirty,
    tabTitle,
    selectedId,
    detail,
    detailLoading,
    draft,
    saveState,
    saveError,
    lastSavedAt,
    externalNotice,
    activeScript,
    isDirty,
    initialize,
    runSearch,
    setDraftTitle,
    setDraftBody,
    setDraftDescription,
    setDraftDialect,
    setDraftDbVersion,
    saveNow,
    flush,
    reloadActive,
    overwriteWithDraft,
    openScript,
    closeEditor,
    closeTab,
    createScript,
    toggleFavorite,
    moveScriptTo,
    setScriptTags,
    trashScript,
    restoreScript,
    purgeScript,
    duplicateScript,
    unarchiveScript,
    archiveDaily,
    reloadDetailLinks,
    setFilter,
    createFolder,
    renameFolder,
    deleteFolder,
    createTag,
    importFiles,
    exportScriptTo,
    exportScriptsTo,
    dismissExternalNotice,
  };
});