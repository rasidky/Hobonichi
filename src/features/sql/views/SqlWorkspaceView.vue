<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { onBeforeRouteLeave } from "vue-router";
import { open, save } from "@tauri-apps/plugin-dialog";
import { FilePlus2, FolderInput, FolderOutput, Search, X } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useSqlStore } from "@/features/sql/stores/sqlStore";
import type { ScriptSummary, SqlDialect, SqlFolder } from "@/shared/types/sql";
import SqlSidebar from "@/features/sql/components/SqlSidebar.vue";
import SqlScriptList from "@/features/sql/components/SqlScriptList.vue";
import SqlEditorPane from "@/features/sql/components/SqlEditorPane.vue";
import SqlTemplatesDialog from "@/features/sql/components/SqlTemplatesDialog.vue";
import NameDialog from "@/features/notes/components/NameDialog.vue";
import ConfirmDialog from "@/features/notes/components/ConfirmDialog.vue";
import ContextMenu from "@/features/notes/components/ContextMenu.vue";
import type { MenuItem } from "@/features/notes/components/contextMenu";
import { usePanelWidth } from "@/features/notes/composables/usePanelWidth";

const store = useSqlStore();
const route = useRoute();
const { tabTitle } = store;
const {
  folders,
  tags,
  scripts,
  filter,
  listLoading,
  totals,
  query,
  searchHits,
  searching,
  openTabIds,
  tabDirty,
  selectedId,
  detail,
  detailLoading,
  draft,
  saveState,
  saveError,
  lastSavedAt,
  externalNotice,
} = storeToRefs(store);

const sidebarPanel = usePanelWidth("hobonichi.sql.width.sidebar", 230, 180, 360);
const listPanel = usePanelWidth("hobonichi.sql.width.list", 300, 220, 480);
const sidebarVisible = ref(localStorage.getItem("hobonichi.sql.sidebar.visible") !== "false");
const viewportWidth = ref(window.innerWidth);
const wide = computed(() => viewportWidth.value >= 1024);
const showEditor = computed(() => selectedId.value !== null);
const listVisible = computed(() => wide.value || !showEditor.value);
const editorVisible = computed(() => wide.value || showEditor.value);
const trashMode = computed(() => filter.value.mode === "trash");
const archivedMode = computed(() => filter.value.mode === "archived");
const versionsOpen = ref(false);
const templatesOpen = ref(false);

const linkedNotes = computed(() => detail.value?.linkedNotes ?? []);
const linkedTasks = computed(() => detail.value?.linkedTasks ?? []);

const counts = computed(() => ({
  all: totals.value.all,
  favorites: totals.value.favorites,
  trash: totals.value.trash,
  archived: totals.value.archived,
}));
const folderCounts = computed(() => totals.value.byFolder);

type DialogKind = "folder" | "renameFolder";
const nameDialog = reactive({
  open: false,
  kind: "folder" as DialogKind,
  targetId: null as string | null,
});
const confirmDialog = reactive({
  open: false,
  title: "",
  message: "",
  confirmLabel: "Confirm",
  danger: false,
  action: null as (() => Promise<unknown> | unknown) | null,
});

function openConfirm(options: {
  title: string;
  message: string;
  confirmLabel?: string;
  danger?: boolean;
  action: () => Promise<unknown> | unknown;
}) {
  confirmDialog.title = options.title;
  confirmDialog.message = options.message;
  confirmDialog.confirmLabel = options.confirmLabel ?? "Confirm";
  confirmDialog.danger = options.danger ?? false;
  confirmDialog.action = options.action;
  confirmDialog.open = true;
}

async function onConfirm() {
  const action = confirmDialog.action;
  confirmDialog.open = false;
  if (action) await action();
}

function selectMode(mode: "all" | "favorites" | "trash" | "archived" | "unfiled") {
  void store.setFilter({ mode, folderId: null, tagId: null, dialect: null });
}

function runArchiveDaily() {
  openConfirm({
    title: "Archive today’s scripts?",
    message:
      "Scripts you updated today move to Archive. They stay on disk and can be restored anytime.",
    confirmLabel: "Archive",
    action: async () => {
      await store.archiveDaily();
    },
  });
}

function toggleVersions() {
  versionsOpen.value = !versionsOpen.value;
}

function selectFolder(folderId: string) {
  void store.setFilter({ mode: "folder", folderId, tagId: null, dialect: null });
}

function selectTag(tagId: string) {
  void store.setFilter({ mode: "tag", tagId, folderId: null, dialect: null });
}

function selectDialect(dialect: SqlDialect) {
  void store.setFilter({ mode: "dialect", dialect, folderId: null, tagId: null });
}

async function newScript(folderId: string | null = null) {
  await store.createScript({ folderId });
}

function openNameDialog(kind: DialogKind, targetId: string | null = null) {
  nameDialog.kind = kind;
  nameDialog.targetId = targetId;
  nameDialog.open = true;
}

async function onNameConfirm(value: string) {
  if (nameDialog.kind === "folder") {
    await store.createFolder(value, nameDialog.targetId);
  } else if (nameDialog.kind === "renameFolder" && nameDialog.targetId) {
    await store.renameFolder(nameDialog.targetId, value);
  }
  nameDialog.open = false;
}

const nameDialogProps = computed(() => {
  if (nameDialog.kind === "renameFolder") {
    const folder = folders.value.find((f) => f.id === nameDialog.targetId);
    return {
      title: "Rename folder",
      label: "Folder name",
      confirmLabel: "Rename",
      initial: folder?.name ?? "",
    };
  }
  return { title: "New folder", label: "Folder name", confirmLabel: "Create folder" };
});

function renameFolder(folder: SqlFolder) {
  openNameDialog("renameFolder", folder.id);
}

function deleteFolder(folder: SqlFolder) {
  openConfirm({
    title: `Delete folder “${folder.name}”?`,
    message: "Scripts in this folder move to “No folder”. Subfolders move up one level.",
    confirmLabel: "Delete folder",
    danger: true,
    action: () => store.deleteFolder(folder.id),
  });
}

const scriptMenu = ref<{ x: number; y: number; items: MenuItem[] } | null>(null);

function openScriptMenu(event: MouseEvent, script: ScriptSummary) {
  scriptMenu.value = {
    x: event.clientX,
    y: event.clientY,
    items: [
      { label: "Open", onSelect: () => void store.openScript(script.id) },
      {
        label: script.isFavorite ? "Remove from favorites" : "Add to favorites",
        onSelect: () => void store.toggleFavorite(script.id),
      },
      {
        label: "Duplicate",
        separatorBefore: true,
        onSelect: () => void store.duplicateScript(script.id),
      },
      {
        label: "Export .sql…",
        onSelect: () => void exportSingle(script.id, script.title),
      },
      trashMode.value
        ? {
            label: "Delete permanently",
            danger: true,
            onSelect: () =>
              openConfirm({
                title: `Delete “${script.title}” permanently?`,
                message: "The .sql file is removed from your workspace.",
                confirmLabel: "Delete",
                danger: true,
                action: () => store.purgeScript(script.id),
              }),
          }
        : {
            label: "Move to trash",
            danger: true,
            onSelect: () => void store.trashScript(script.id),
          },
    ],
  };
}

async function exportSingle(id: string, title: string) {
  const path = await save({
    title: "Export SQL script",
    defaultPath: `${title.replace(/[^\w.-]+/g, "_") || "script"}.sql`,
    filters: [{ name: "SQL", extensions: ["sql"] }],
  });
  if (!path) return;
  await store.exportScriptTo(id, path);
}

async function exportVisibleList() {
  if (scripts.value.length === 0) return;
  const target = await open({ directory: true, multiple: false, title: "Export scripts to folder" });
  if (!target || Array.isArray(target)) return;
  await store.exportScriptsTo(
    scripts.value.map((s) => s.id),
    target,
  );
}

async function importSql() {
  const picked = await open({
    title: "Import SQL files",
    multiple: true,
    filters: [{ name: "SQL", extensions: ["sql"] }],
  });
  if (!picked) return;
  const files = Array.isArray(picked) ? picked : [picked];
  await store.importFiles(files);
}

function createTagFromEditor(name: string) {
  void (async () => {
    const tag = await store.createTag(name);
    if (tag && detail.value) {
      const ids = [...new Set([...detail.value.script.tags.map((t) => t.id), tag.id])];
      await store.setScriptTags(detail.value.script.id, ids);
    }
  })();
}

let searchTimer: ReturnType<typeof setTimeout> | null = null;
watch(query, (value) => {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    searchTimer = null;
    void store.runSearch(value);
  }, 180);
});

watch(sidebarVisible, (v) => localStorage.setItem("hobonichi.sql.sidebar.visible", v ? "true" : "false"));

function onResize() {
  viewportWidth.value = window.innerWidth;
}

onMounted(async () => {
  window.addEventListener("resize", onResize);
  window.addEventListener("beforeunload", () => void store.flush());
  await store.initialize();
  const script = route.query.script;
  if (typeof script === "string") await store.openScript(script);
});

onBeforeUnmount(() => {
  window.removeEventListener("resize", onResize);
  if (searchTimer) clearTimeout(searchTimer);
  void store.flush();
});

onBeforeRouteLeave(async () => store.flush());
</script>

<template>
  <div class="flex h-full min-h-0 min-w-0 bg-white dark:bg-zinc-950">
    <aside
      v-if="sidebarVisible"
      class="relative flex shrink-0 flex-col border-r border-zinc-200 bg-zinc-50/70 dark:border-zinc-800 dark:bg-zinc-900/40"
      :style="{ width: `${sidebarPanel.width.value}px` }"
      aria-label="SQL navigation"
    >
      <div class="flex h-11 shrink-0 items-center justify-between border-b border-zinc-200 px-3 dark:border-zinc-800">
        <span class="text-xs font-semibold uppercase tracking-wider text-zinc-500">Scripts</span>
        <div class="flex items-center gap-0.5">
          <button
            type="button"
            class="rounded px-1.5 py-1 text-[10px] font-medium text-zinc-500 hover:bg-zinc-200 dark:hover:bg-zinc-800"
            title="From template"
            @click="templatesOpen = true"
          >
            Template
          </button>
          <button
            type="button"
            class="rounded p-1 text-zinc-500 hover:bg-zinc-200 dark:hover:bg-zinc-800"
            title="New script"
            @click="newScript()"
          >
            <FilePlus2 class="size-4" />
          </button>
        </div>
      </div>
      <SqlSidebar
        class="min-h-0 flex-1"
        :folders="folders"
        :tags="tags"
        :counts="counts"
        :folder-counts="folderCounts"
        :active-mode="filter.mode"
        :active-folder-id="filter.folderId"
        :active-tag-id="filter.tagId"
        :active-dialect="filter.dialect"
        @select-mode="selectMode"
        @select-folder="selectFolder"
        @select-tag="selectTag"
        @select-dialect="selectDialect"
        @create-script="(id) => newScript(id)"
        @create-folder="(pid) => openNameDialog('folder', pid)"
        @rename-folder="renameFolder"
        @delete-folder="deleteFolder"
        @create-tag="(name) => void store.createTag(name)"
        @archive-daily="runArchiveDaily"
      />
      <div
        class="absolute -right-1 top-0 z-10 h-full w-2 cursor-col-resize"
        @mousedown.prevent="sidebarPanel.startDrag"
      />
    </aside>

    <section
      v-show="listVisible"
      class="relative flex shrink-0 flex-col border-r border-zinc-200 dark:border-zinc-800"
      :style="{ width: wide ? `${listPanel.width.value}px` : '100%' }"
    >
      <header class="flex h-11 shrink-0 items-center gap-2 border-b border-zinc-200 px-2 dark:border-zinc-800">
        <div class="relative min-w-0 flex-1">
          <Search class="pointer-events-none absolute left-2 top-1/2 size-3.5 -translate-y-1/2 text-zinc-400" />
          <input
            v-model="query"
            type="search"
            placeholder="Search scripts…"
            class="h-8 w-full rounded-md border border-zinc-300 bg-white pl-8 pr-8 text-sm dark:border-zinc-700 dark:bg-zinc-900"
            aria-label="Search SQL scripts"
          />
          <button
            v-if="query"
            type="button"
            class="absolute right-1 top-1/2 -translate-y-1/2 rounded p-1 text-zinc-400 hover:text-zinc-700"
            aria-label="Clear search"
            @click="query = ''"
          >
            <X class="size-3.5" />
          </button>
        </div>
        <button
          type="button"
          class="rounded p-1.5 text-zinc-500 hover:bg-zinc-100 dark:hover:bg-zinc-800"
          title="Import .sql files"
          @click="importSql"
        >
          <FolderInput class="size-4" />
        </button>
        <button
          type="button"
          class="rounded p-1.5 text-zinc-500 hover:bg-zinc-100 dark:hover:bg-zinc-800"
          title="Export listed scripts"
          @click="exportVisibleList"
        >
          <FolderOutput class="size-4" />
        </button>
      </header>
      <SqlScriptList
        class="min-h-0 flex-1"
        :scripts="scripts"
        :loading="listLoading"
        :selected-id="selectedId"
        :search-hits="searchHits"
        :search-query="query"
        :searching="searching"
        :trash-mode="trashMode"
        @select="(id) => void store.openScript(id)"
        @toggle-favorite="(id) => void store.toggleFavorite(id)"
        @context-menu="openScriptMenu"
      />
      <div
        v-if="wide"
        class="absolute -right-1 top-0 z-10 h-full w-2 cursor-col-resize"
        @mousedown.prevent="listPanel.startDrag"
      />
    </section>

    <main v-show="editorVisible" class="flex min-w-0 flex-1 flex-col">
      <SqlEditorPane
        class="min-h-0 flex-1"
        :detail="detail"
        :open-tab-ids="openTabIds"
        :tab-dirty="tabDirty"
        :tab-title="tabTitle"
        :active-id="selectedId"
        :title="draft.title"
        :body="draft.body"
        :description="draft.description"
        :dialect="draft.dialect"
        :db-version="draft.dbVersion"
        :save-state="saveState"
        :save-error="saveError"
        :last-saved-at="lastSavedAt"
        :loading="detailLoading"
        :external-notice="externalNotice"
        :all-tags="tags"
        :trash-mode="trashMode"
        :archived-mode="archivedMode"
        :linked-notes="linkedNotes"
        :linked-tasks="linkedTasks"
        :versions-open="versionsOpen"
        @update:title="store.setDraftTitle"
        @update:body="store.setDraftBody"
        @update:description="store.setDraftDescription"
        @update:dialect="store.setDraftDialect"
        @update:db-version="store.setDraftDbVersion"
        @save="() => void store.saveNow(false)"
        @select-tab="(id) => void store.openScript(id)"
        @close-tab="(id) => void store.closeTab(id)"
        @toggle-favorite="() => detail && void store.toggleFavorite(detail.script.id)"
        @set-tags="(ids) => detail && void store.setScriptTags(detail.script.id, ids)"
        @create-tag="createTagFromEditor"
        @export="() => detail && void exportSingle(detail.script.id, draft.title)"
        @reload="() => void store.reloadActive()"
        @overwrite="() => void store.overwriteWithDraft()"
        @trash="() => detail && void store.trashScript(detail.script.id)"
        @restore="() => detail && void store.restoreScript(detail.script.id)"
        @purge="
          () =>
            detail &&
            openConfirm({
              title: 'Delete permanently?',
              message: 'The .sql file is removed from disk.',
              confirmLabel: 'Delete',
              danger: true,
              action: () => store.purgeScript(detail!.script.id),
            })
        "
        @duplicate="() => detail && void store.duplicateScript(detail.script.id)"
        @dismiss-external="store.dismissExternalNotice"
        @toggle-versions="toggleVersions"
        @links-updated="() => void store.reloadDetailLinks()"
        @version-restored="() => void store.reloadActive()"
        @unarchive="() => detail && void store.unarchiveScript(detail.script.id)"
      />
    </main>

    <button
      v-if="!wide && showEditor"
      type="button"
      class="fixed bottom-4 left-4 z-30 rounded-full bg-zinc-900 px-3 py-2 text-xs text-white shadow-lg dark:bg-zinc-100 dark:text-zinc-900"
      @click="void store.closeEditor()"
    >
      ← List
    </button>

    <NameDialog
      v-if="nameDialog.open"
      v-bind="nameDialogProps"
      @confirm="onNameConfirm"
      @cancel="nameDialog.open = false"
    />
    <ConfirmDialog
      v-if="confirmDialog.open"
      :title="confirmDialog.title"
      :message="confirmDialog.message"
      :confirm-label="confirmDialog.confirmLabel"
      :danger="confirmDialog.danger"
      @confirm="onConfirm"
      @cancel="confirmDialog.open = false"
    />
    <ContextMenu
      v-if="scriptMenu"
      :x="scriptMenu.x"
      :y="scriptMenu.y"
      :items="scriptMenu.items"
      @close="scriptMenu = null"
    />
    <SqlTemplatesDialog
      v-model="templatesOpen"
      @created="(id) => void store.openScript(id)"
    />
  </div>
</template>