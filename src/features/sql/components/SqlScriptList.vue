<script setup lang="ts">
import { computed } from "vue";
import { Database, Star, Trash2 } from "@lucide/vue";
import type { ScriptSummary, SqlSearchHit } from "@/shared/types/sql";
import { formatRelativeTime, parseSnippet } from "@/features/notes/utils/markdown";

const props = defineProps<{
  scripts: ScriptSummary[];
  loading: boolean;
  selectedId: string | null;
  searchHits: SqlSearchHit[] | null;
  searchQuery: string;
  searching: boolean;
  trashMode: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
  toggleFavorite: [id: string];
  contextMenu: [event: MouseEvent, script: ScriptSummary];
}>();

const hitMap = computed(() => {
  const map = new Map<string, SqlSearchHit>();
  for (const hit of props.searchHits ?? []) map.set(hit.scriptId, hit);
  return map;
});

const visibleScripts = computed(() => {
  if (!props.searchHits) return props.scripts;
  const byId = new Map(props.scripts.map((s) => [s.id, s]));
  return props.searchHits
    .map((hit) => byId.get(hit.scriptId) ?? null)
    .filter((script): script is ScriptSummary => script !== null);
});

const emptyTitle = computed(() => {
  if (props.searchQuery.trim()) return "No matching scripts";
  if (props.trashMode) return "Trash is empty";
  return "No scripts here";
});

const dialectLabel = (dialect: string) => dialect.charAt(0).toUpperCase() + dialect.slice(1);
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div
      v-if="loading || searching"
      class="px-3 py-2 text-xs text-zinc-500 dark:text-zinc-400"
      role="status"
    >
      {{ searching ? "Searching…" : "Loading scripts…" }}
    </div>

    <div v-else-if="visibleScripts.length === 0" class="px-4 py-10 text-center">
      <Database class="mx-auto mb-2 size-8 text-zinc-300 dark:text-zinc-600" stroke-width="1.5" />
      <p class="text-sm font-medium text-zinc-700 dark:text-zinc-200">{{ emptyTitle }}</p>
      <p class="mt-1 text-xs text-zinc-500 dark:text-zinc-400">
        Scripts are stored as <code class="text-[10px]">.sql</code> files in your workspace.
      </p>
    </div>

    <ul v-else class="min-h-0 flex-1 divide-y divide-zinc-100 overflow-y-auto dark:divide-zinc-800/80">
      <li v-for="script in visibleScripts" :key="script.id">
        <button
          type="button"
          class="group block w-full px-3 py-2.5 text-left transition focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-zinc-400"
          :class="
            selectedId === script.id
              ? 'bg-zinc-200/90 dark:bg-zinc-800'
              : 'hover:bg-zinc-100 dark:hover:bg-zinc-900'
          "
          :aria-current="selectedId === script.id ? 'true' : undefined"
          @click="emit('select', script.id)"
          @contextmenu.prevent="emit('contextMenu', $event, script)"
        >
          <div class="flex items-start gap-2">
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-1.5">
                <span class="truncate text-sm font-medium text-zinc-900 dark:text-zinc-100">
                  {{ script.title }}
                </span>
                <span
                  class="shrink-0 rounded bg-zinc-200 px-1 py-px font-mono text-[9px] uppercase text-zinc-600 dark:bg-zinc-800 dark:text-zinc-400"
                >
                  {{ dialectLabel(script.dialect) }}
                </span>
              </div>
              <p class="mt-0.5 line-clamp-2 text-xs text-zinc-500 dark:text-zinc-400">
                <template v-if="searchQuery.trim() && hitMap.get(script.id)">
                  <template
                    v-for="(part, index) in parseSnippet(hitMap.get(script.id)!.snippet)"
                    :key="index"
                  >
                    <mark
                      v-if="part.match"
                      class="rounded-sm bg-amber-200/80 px-0.5 text-zinc-900 dark:bg-amber-500/30 dark:text-amber-100"
                    >{{ part.text }}</mark>
                    <template v-else>{{ part.text }}</template>
                  </template>
                </template>
                <template v-else>{{ script.description || "No description" }}</template>
              </p>
            </div>
            <div class="flex shrink-0 flex-col items-end gap-1">
              <span class="whitespace-nowrap font-mono text-[10px] text-zinc-400">
                {{ formatRelativeTime(script.updatedAt) }}
              </span>
              <button
                v-if="!trashMode"
                type="button"
                class="rounded p-1 transition"
                :class="
                  script.isFavorite
                    ? 'text-amber-500'
                    : 'text-zinc-300 opacity-0 group-hover:opacity-100 hover:text-amber-500 focus-visible:opacity-100 dark:text-zinc-600'
                "
                :aria-label="script.isFavorite ? 'Remove from favorites' : 'Add to favorites'"
                @click.stop="emit('toggleFavorite', script.id)"
              >
                <Star class="size-3.5" :fill="script.isFavorite ? 'currentColor' : 'none'" />
              </button>
              <Trash2 v-if="trashMode" class="size-3.5 text-zinc-400" aria-hidden="true" />
            </div>
          </div>
          <div v-if="script.tags.length > 0" class="mt-1.5 flex flex-wrap gap-1">
            <span
              v-for="tag in script.tags"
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
        </button>
      </li>
    </ul>
  </div>
</template>