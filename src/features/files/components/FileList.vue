<script setup lang="ts">
import { computed } from "vue";
import { File, Star } from "@lucide/vue";
import type { FileSearchHit, FileSummary } from "@/shared/types/files";
import { extLabel, formatBytes } from "@/features/files/utils/format";
import { formatRelativeTime, parseSnippet } from "@/features/notes/utils/markdown";

const props = defineProps<{
  files: FileSummary[];
  loading: boolean;
  selectedId: string | null;
  selectedIds: Set<string>;
  searchHits: FileSearchHit[] | null;
  searchQuery: string;
  searching: boolean;
  trashMode: boolean;
  grid: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
  toggleSelect: [id: string];
  toggleFavorite: [id: string];
  contextMenu: [event: MouseEvent, file: FileSummary];
}>();

const hitMap = computed(() => {
  const map = new Map<string, FileSearchHit>();
  for (const hit of props.searchHits ?? []) map.set(hit.fileId, hit);
  return map;
});

const visible = computed(() => {
  if (!props.searchHits) return props.files;
  const byId = new Map(props.files.map((f) => [f.id, f]));
  return props.searchHits
    .map((h) => byId.get(h.fileId) ?? null)
    .filter((f): f is FileSummary => f !== null);
});
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div v-if="loading || searching" class="px-3 py-2 text-xs text-zinc-500" role="status">
      {{ searching ? "Searching…" : "Loading…" }}
    </div>
    <p v-else-if="visible.length === 0" class="px-4 py-10 text-center text-sm text-zinc-500">
      No files in this view.
    </p>
    <ul
      v-else
      class="min-h-0 flex-1 overflow-y-auto p-2"
      :class="grid ? 'grid grid-cols-2 gap-2 xl:grid-cols-3' : 'space-y-1'"
    >
      <li v-for="file in visible" :key="file.id">
        <button
          type="button"
          class="flex w-full gap-2 rounded-md border border-transparent p-2 text-left text-sm transition hover:bg-zinc-100 dark:hover:bg-zinc-900"
          :class="selectedId === file.id ? 'border-zinc-300 bg-zinc-100 dark:border-zinc-700 dark:bg-zinc-900' : ''"
          @click="emit('select', file.id)"
          @contextmenu.prevent="emit('contextMenu', $event, file)"
        >
          <input
            type="checkbox"
            class="mt-1 shrink-0"
            :checked="selectedIds.has(file.id)"
            @click.stop="emit('toggleSelect', file.id)"
          />
          <File class="mt-0.5 size-4 shrink-0 text-zinc-400" />
          <span class="min-w-0 flex-1">
            <span class="flex items-center gap-1.5">
              <span class="truncate font-medium text-zinc-900 dark:text-zinc-100">{{ file.displayName }}</span>
              <span class="rounded bg-zinc-200 px-1 font-mono text-[9px] dark:bg-zinc-800">{{ extLabel(file.fileExtension) }}</span>
              <span
                v-if="file.storageMode === 'referenced'"
                class="rounded bg-sky-100 px-1 text-[9px] text-sky-800 dark:bg-sky-950 dark:text-sky-200"
              >ref</span>
              <span
                v-if="file.refStatus === 'missing'"
                class="rounded bg-red-100 px-1 text-[9px] text-red-700 dark:bg-red-950 dark:text-red-300"
              >missing</span>
            </span>
            <span class="mt-0.5 block text-xs text-zinc-500">
              <template v-if="searchQuery && hitMap.get(file.id)">
                <template v-for="(part, i) in parseSnippet(hitMap.get(file.id)!.snippet)" :key="i">
                  <mark v-if="part.match" class="bg-amber-200/80 dark:bg-amber-500/30">{{ part.text }}</mark>
                  <template v-else>{{ part.text }}</template>
                </template>
              </template>
              <template v-else>{{ file.description || file.originalFilename }}</template>
            </span>
            <span class="mt-1 block font-mono text-[10px] text-zinc-400">
              {{ formatBytes(file.sizeBytes) }} · {{ formatRelativeTime(file.updatedAt) }}
            </span>
          </span>
          <button
            v-if="!trashMode"
            type="button"
            class="shrink-0 rounded p-1"
            :class="file.isFavorite ? 'text-amber-500' : 'text-zinc-300 hover:text-amber-500'"
            @click.stop="emit('toggleFavorite', file.id)"
          >
            <Star class="size-3.5" :fill="file.isFavorite ? 'currentColor' : 'none'" />
          </button>
        </button>
      </li>
    </ul>
  </div>
</template>