<script setup lang="ts">
import { computed, ref } from "vue";
import { Archive, Database, FolderPlus, Hash, Plus, Star, Trash2 } from "@lucide/vue";
import type { Tag } from "@/shared/types/notes";
import type { SqlDialect, SqlFolder } from "@/shared/types/sql";
import { SQL_DIALECT_OPTIONS } from "@/shared/types/sql";
import SqlFolderTree from "@/features/sql/components/SqlFolderTree.vue";

const props = defineProps<{
  folders: SqlFolder[];
  tags: Tag[];
  counts: { all: number; favorites: number; trash: number; archived: number };
  folderCounts: Record<string, number>;
  activeMode: string;
  activeFolderId: string | null;
  activeTagId: string | null;
  activeDialect: SqlDialect | null;
}>();

const emit = defineEmits<{
  selectMode: [mode: "all" | "favorites" | "trash" | "archived" | "unfiled"];
  archiveDaily: [];
  selectFolder: [folderId: string];
  selectTag: [tagId: string];
  selectDialect: [dialect: SqlDialect];
  createScript: [folderId: string | null];
  createFolder: [parentId: string | null];
  renameFolder: [folder: SqlFolder];
  deleteFolder: [folder: SqlFolder];
  createTag: [name: string];
}>();

const showTagInput = ref(false);
const newTagName = ref("");

const navItems = computed(() => [
  { mode: "all" as const, label: "All scripts", icon: Database, count: props.counts.all },
  { mode: "favorites" as const, label: "Favorites", icon: Star, count: props.counts.favorites },
  { mode: "trash" as const, label: "Trash", icon: Trash2, count: props.counts.trash },
  { mode: "archived" as const, label: "Archive", icon: Archive, count: props.counts.archived },
]);

function submitTag() {
  const name = newTagName.value.trim().replace(/^#/, "");
  if (!name) return;
  newTagName.value = "";
  showTagInput.value = false;
  emit("createTag", name);
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="flex-1 space-y-4 overflow-y-auto px-2 py-3">
      <nav class="space-y-0.5" aria-label="Script views">
        <button
          v-for="item in navItems"
          :key="item.mode"
          type="button"
          class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm"
          :class="
            activeMode === item.mode
              ? 'bg-zinc-200 font-medium text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50'
              : 'text-zinc-600 hover:bg-zinc-200/70 dark:text-zinc-400 dark:hover:bg-zinc-800/70'
          "
          @click="emit('selectMode', item.mode)"
        >
          <component :is="item.icon" class="size-4 shrink-0 opacity-70" aria-hidden="true" />
          <span class="flex-1 truncate">{{ item.label }}</span>
          <span class="font-mono text-[10px] text-zinc-400">{{ item.count }}</span>
        </button>
      </nav>

      <button
        type="button"
        class="mx-2 flex w-[calc(100%-1rem)] items-center justify-center gap-1 rounded-md border border-dashed border-zinc-300 px-2 py-1.5 text-xs text-zinc-600 hover:bg-zinc-100 dark:border-zinc-600 dark:text-zinc-400 dark:hover:bg-zinc-800"
        @click="emit('archiveDaily')"
      >
        <Archive class="size-3.5" />
        Archive today’s scripts
      </button>

      <section>
        <header class="mb-1 flex items-center justify-between px-2">
          <h2 class="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">Folders</h2>
          <button
            type="button"
            class="rounded p-0.5 text-zinc-400 hover:bg-zinc-200 hover:text-zinc-700 dark:hover:bg-zinc-800 dark:hover:text-zinc-200"
            title="New folder"
            aria-label="New folder"
            @click="emit('createFolder', null)"
          >
            <FolderPlus class="size-3.5" />
          </button>
        </header>
        <button
          type="button"
          class="mb-0.5 flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm"
          :class="
            activeMode === 'unfiled'
              ? 'bg-zinc-200 font-medium text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50'
              : 'text-zinc-600 hover:bg-zinc-200/70 dark:text-zinc-400 dark:hover:bg-zinc-800/70'
          "
          @click="emit('selectMode', 'unfiled')"
        >
          <Database class="size-4 shrink-0 opacity-70" aria-hidden="true" />
          <span class="flex-1 truncate">No folder</span>
        </button>
        <SqlFolderTree
          v-if="folders.length > 0"
          :folders="folders"
          :counts="folderCounts"
          :active-folder-id="activeFolderId"
          :active-mode="activeMode"
          @select="(id) => emit('selectFolder', id)"
          @create-script="(id) => emit('createScript', id)"
          @create-subfolder="(id) => emit('createFolder', id)"
          @rename="(f) => emit('renameFolder', f)"
          @remove="(f) => emit('deleteFolder', f)"
        />
        <p v-else class="px-2 py-1 text-xs text-zinc-400">No folders yet.</p>
      </section>

      <section>
        <header class="mb-1 px-2">
          <h2 class="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">Dialect</h2>
        </header>
        <button
          v-for="opt in SQL_DIALECT_OPTIONS"
          :key="opt.value"
          type="button"
          class="flex w-full items-center gap-2 rounded-md px-2 py-1 text-left text-sm"
          :class="
            activeMode === 'dialect' && activeDialect === opt.value
              ? 'bg-zinc-200 font-medium text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50'
              : 'text-zinc-600 hover:bg-zinc-200/70 dark:text-zinc-400 dark:hover:bg-zinc-800/70'
          "
          @click="emit('selectDialect', opt.value)"
        >
          <span class="truncate">{{ opt.label }}</span>
        </button>
      </section>

      <section>
        <header class="mb-1 flex items-center justify-between px-2">
          <h2 class="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">Tags</h2>
          <button
            type="button"
            class="rounded p-0.5 text-zinc-400 hover:bg-zinc-200 hover:text-zinc-700 dark:hover:bg-zinc-800 dark:hover:text-zinc-200"
            title="New tag"
            aria-label="New tag"
            @click="showTagInput = true"
          >
            <Plus class="size-3.5" />
          </button>
        </header>

        <form v-if="showTagInput" class="mb-1 flex items-center gap-1 px-1" @submit.prevent="submitTag">
          <div class="relative flex-1">
            <Hash class="pointer-events-none absolute left-2 top-1/2 size-3 -translate-y-1/2 text-zinc-400" />
            <input
              v-model="newTagName"
              type="text"
              maxlength="40"
              placeholder="Tag name"
              class="h-7 w-full rounded-md border border-zinc-300 bg-white pl-6 pr-2 text-xs focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-zinc-300 dark:border-zinc-700 dark:bg-zinc-900"
              autofocus
              @keydown.esc="showTagInput = false; newTagName = ''"
            />
          </div>
          <button
            type="submit"
            class="h-7 rounded-md bg-zinc-900 px-2 text-xs font-medium text-white disabled:opacity-40 dark:bg-zinc-100 dark:text-zinc-900"
            :disabled="!newTagName.trim()"
          >
            Add
          </button>
        </form>

        <p v-if="tags.length === 0 && !showTagInput" class="px-2 py-1 text-xs text-zinc-400">
          No tags yet.
        </p>

        <div
          v-for="tag in tags"
          :key="tag.id"
          class="flex items-center rounded-md text-sm"
          :class="
            activeMode === 'tag' && activeTagId === tag.id
              ? 'bg-zinc-200 text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50'
              : 'text-zinc-600 hover:bg-zinc-200/70 dark:text-zinc-400 dark:hover:bg-zinc-800/70'
          "
        >
          <button
            type="button"
            class="flex min-w-0 flex-1 items-center gap-2 px-2 py-1.5 text-left"
            @click="emit('selectTag', tag.id)"
          >
            <span
              class="size-2 shrink-0 rounded-full"
              :style="{ backgroundColor: tag.color ?? '#a1a1aa' }"
              aria-hidden="true"
            />
            <span class="truncate">{{ tag.name }}</span>
          </button>
        </div>
      </section>
    </div>
  </div>
</template>