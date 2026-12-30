<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight, Folder, FolderOpen, FolderPlus, Pencil, Trash2 } from "@lucide/vue";
import type { FileFolder } from "@/shared/types/files";
import ContextMenu from "@/features/notes/components/ContextMenu.vue";
import type { MenuItem } from "@/features/notes/components/contextMenu";

const props = withDefaults(
  defineProps<{
    folders: FileFolder[];
    counts: Record<string, number>;
    activeFolderId: string | null;
    activeMode: string;
    rootParentId?: string | null;
  }>(),
  { rootParentId: null },
);

const emit = defineEmits<{
  select: [folderId: string];
  createSubfolder: [parentId: string];
  rename: [folder: FileFolder];
  remove: [folder: FileFolder];
}>();

const collapsed = ref<Set<string>>(new Set());
const menu = ref<{ x: number; y: number } | null>(null);
const menuItems = ref<MenuItem[]>([]);

interface FolderNode {
  folder: FileFolder;
  children: FolderNode[];
  totalCount: number;
}

const tree = computed((): FolderNode[] => {
  const childrenOf = (id: string) => props.folders.filter((f) => f.parentId === id);
  const countFor = (id: string): number => {
    let total = props.counts[id] ?? 0;
    for (const child of childrenOf(id)) total += countFor(child.id);
    return total;
  };
  const build = (parentId: string | null): FolderNode[] =>
    props.folders
      .filter((f) => (f.parentId ?? null) === parentId)
      .map((folder) => ({
        folder,
        children: build(folder.id),
        totalCount: countFor(folder.id),
      }));
  return build(props.rootParentId);
});

function toggle(id: string) {
  const next = new Set(collapsed.value);
  if (next.has(id)) next.delete(id);
  else next.add(id);
  collapsed.value = next;
}

function isOpen(id: string) {
  return !collapsed.value.has(id);
}

function isActive(folder: FileFolder) {
  return props.activeMode === "folder" && props.activeFolderId === folder.id;
}

function openMenu(event: MouseEvent, folder: FileFolder) {
  menu.value = { x: event.clientX, y: event.clientY };
  menuItems.value = [
    { label: "New subfolder", icon: FolderPlus, onSelect: () => emit("createSubfolder", folder.id) },
    {
      label: "Rename",
      icon: Pencil,
      separatorBefore: true,
      onSelect: () => emit("rename", folder),
    },
    { label: "Delete folder", icon: Trash2, danger: true, onSelect: () => emit("remove", folder) },
  ];
}
</script>

<template>
  <div class="select-none">
    <template v-for="node in tree" :key="node.folder.id">
      <div
        class="group flex items-center gap-1 rounded-md pr-1 text-sm"
        :class="
          isActive(node.folder)
            ? 'bg-zinc-200 text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50'
            : 'text-zinc-600 hover:bg-zinc-200/70 dark:text-zinc-400 dark:hover:bg-zinc-800/70'
        "
      >
        <button type="button" class="flex size-5 shrink-0 items-center justify-center" @click="toggle(node.folder.id)">
          <ChevronDown v-if="isOpen(node.folder.id) && node.children.length" class="size-3.5" />
          <ChevronRight v-else-if="node.children.length" class="size-3.5" />
          <span v-else class="size-3.5" />
        </button>
        <button
          type="button"
          class="flex min-w-0 flex-1 items-center gap-1.5 py-1 text-left"
          @click="emit('select', node.folder.id)"
          @contextmenu.prevent="openMenu($event, node.folder)"
        >
          <FolderOpen v-if="isActive(node.folder)" class="size-4 shrink-0 opacity-70" />
          <Folder v-else class="size-4 shrink-0 opacity-70" />
          <span class="truncate">{{ node.folder.name }}</span>
        </button>
        <span class="font-mono text-[10px] text-zinc-400">{{ node.totalCount }}</span>
      </div>
      <div v-if="isOpen(node.folder.id) && node.children.length" class="ml-3 border-l border-zinc-200 pl-1 dark:border-zinc-800">
        <FileFolderTree
          :folders="folders"
          :counts="counts"
          :active-folder-id="activeFolderId"
          :active-mode="activeMode"
          :root-parent-id="node.folder.id"
          @select="(id) => emit('select', id)"
          @create-subfolder="(id) => emit('createSubfolder', id)"
          @rename="(f) => emit('rename', f)"
          @remove="(f) => emit('remove', f)"
        />
      </div>
    </template>
    <ContextMenu v-if="menu" :x="menu.x" :y="menu.y" :items="menuItems" @close="menu = null" />
  </div>
</template>