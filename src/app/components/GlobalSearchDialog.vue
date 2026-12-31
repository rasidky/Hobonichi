<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { Search } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useUiStore } from "@/app/stores/ui";
import HiDialog from "@/shared/ui/HiDialog.vue";
import HiInput from "@/shared/ui/HiInput.vue";
import HiEmptyState from "@/shared/ui/HiEmptyState.vue";
import HiButton from "@/shared/ui/HiButton.vue";
import * as searchApi from "@/features/search/api/searchApi";
import { openSearchHit, pushRecentQuery, readRecentQueries } from "@/features/search/utils/navigate";
import { renderSnippet } from "@/features/search/utils/snippet";
import type { GlobalSearchHit, SavedSearch } from "@/shared/types/search";
import { SEARCH_ENTITY_LABELS, SEARCH_SYNTAX_HINT } from "@/shared/types/search";
import { useErrorStore } from "@/app/stores/error";

const ui = useUiStore();
const router = useRouter();
const errorStore = useErrorStore();
const { searchOpen } = storeToRefs(ui);

const query = ref("");
const savedSearches = ref<SavedSearch[]>([]);
const saveName = ref("");
const saving = ref(false);
const showSyntax = ref(false);
const hits = ref<GlobalSearchHit[]>([]);
const loading = ref(false);
const selected = ref(0);
const includeTrash = ref(false);
const includeArchived = ref(false);
const typeFilters = ref<Record<string, boolean>>({
  note: true,
  task: true,
  sql: true,
  file: true,
  journal: true,
  event: true,
  project: true,
});

let searchSeq = 0;
let debounceTimer: ReturnType<typeof setTimeout> | null = null;


function activeEntityTypes(): string[] {
  return Object.entries(typeFilters.value)
    .filter(([, on]) => on)
    .map(([k]) => k);
}

async function runSearch() {
  const text = query.value.trim();
  if (!text) {
    hits.value = [];
    return;
  }
  const seq = ++searchSeq;
  loading.value = true;
  try {
    const result = await searchApi.globalSearch({
      query: text,
      entityTypes: activeEntityTypes(),
      includeTrash: includeTrash.value,
      includeArchived: includeArchived.value,
      limit: 50,
      offset: 0,
    });
    if (seq !== searchSeq) return;
    hits.value = result.hits;
    selected.value = 0;
  } catch {
    if (seq === searchSeq) hits.value = [];
  } finally {
    if (seq === searchSeq) loading.value = false;
  }
}

function scheduleSearch() {
  if (debounceTimer) clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => void runSearch(), 220);
}

function close() {
  ui.closeSearch();
}

function activate(hit: GlobalSearchHit) {
  pushRecentQuery(query.value);
  close();
  openSearchHit(router, hit);
}

function onKeydown(event: KeyboardEvent) {
  if (!searchOpen.value) return;
  if (event.key === "ArrowDown") {
    event.preventDefault();
    selected.value = Math.min(selected.value + 1, Math.max(0, hits.value.length - 1));
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    selected.value = Math.max(selected.value - 1, 0);
  } else if (event.key === "Enter" && hits.value[selected.value]) {
    event.preventDefault();
    activate(hits.value[selected.value]);
  }
}

async function loadSavedSearches() {
  try {
    savedSearches.value = await searchApi.listSavedSearches();
  } catch (err) {
    errorStore.report(err, "Load saved searches");
    savedSearches.value = [];
  }
}

async function saveCurrentSearch() {
  const q = query.value.trim();
  const name = saveName.value.trim();
  if (!q || !name) return;
  saving.value = true;
  try {
    const created = await searchApi.createSavedSearch({ name, query: q });
    savedSearches.value = [...savedSearches.value, created].sort(
      (a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name),
    );
    saveName.value = "";
  } catch (err) {
    errorStore.report(err, "Save search");
  } finally {
    saving.value = false;
  }
}

async function removeSavedSearch(id: string) {
  try {
    await searchApi.deleteSavedSearch(id);
    savedSearches.value = savedSearches.value.filter((s) => s.id !== id);
  } catch (err) {
    errorStore.report(err, "Delete saved search");
  }
}

function applySaved(search: SavedSearch) {
  query.value = search.query;
}

watch(searchOpen, async (open) => {
  if (open) {
    query.value = "";
    hits.value = [];
    selected.value = 0;
    saveName.value = "";
    void loadSavedSearches();
    await nextTick();
    document.getElementById("global-search-input")?.focus();
    window.addEventListener("keydown", onKeydown);
  } else {
    window.removeEventListener("keydown", onKeydown);
  }
});

watch([query, typeFilters, includeTrash, includeArchived], scheduleSearch, { deep: true });

const recentQueries = computed(() => readRecentQueries());
</script>

<template>
  <HiDialog
    v-model="searchOpen"
    title="Search"
    description="Search across notes, tasks, SQL, files, journal, and calendar."
    close-label="Close"
    @update:model-value="(v: boolean) => !v && close()"
  >
    <label class="sr-only" for="global-search-input">Search</label>
    <div class="relative">
      <Search
        class="pointer-events-none absolute left-3 top-1/2 z-10 size-4 -translate-y-1/2 text-zinc-400"
        aria-hidden="true"
      />
      <HiInput
        id="global-search-input"
        v-model="query"
        placeholder="Search workspace…"
        autocomplete="off"
        class="pl-9"
      />
    </div>

    <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-zinc-500">
      <button
        type="button"
        class="underline-offset-2 hover:underline"
        @click="showSyntax = !showSyntax"
      >
        {{ showSyntax ? "Hide" : "Show" }} query syntax
      </button>
      <span v-if="showSyntax" class="w-full font-mono text-[11px] text-zinc-600 dark:text-zinc-400">
        {{ SEARCH_SYNTAX_HINT }}
      </span>
    </div>

    <div class="mt-3 flex flex-wrap gap-2 text-xs">
      <label v-for="(label, key) in SEARCH_ENTITY_LABELS" :key="key" class="flex items-center gap-1">
        <input v-model="typeFilters[key]" type="checkbox" />
        {{ label }}
      </label>
      <label class="ml-auto flex items-center gap-1 text-zinc-500">
        <input v-model="includeArchived" type="checkbox" />
        Archived
      </label>
      <label class="flex items-center gap-1 text-zinc-500">
        <input v-model="includeTrash" type="checkbox" />
        Trash
      </label>
    </div>

    <div v-if="query.trim()" class="mt-3 flex flex-wrap items-end gap-2">
      <div class="min-w-0 flex-1">
        <label class="text-xs text-zinc-500" for="saved-search-name">Save as</label>
        <HiInput
          id="saved-search-name"
          v-model="saveName"
          placeholder="Name this search"
          class="mt-1"
          @keydown.enter.prevent="saveCurrentSearch"
        />
      </div>
      <HiButton
        size="sm"
        variant="secondary"
        :disabled="!saveName.trim() || saving"
        @click="saveCurrentSearch"
      >
        Save
      </HiButton>
    </div>

    <p v-if="loading" class="mt-3 text-xs text-zinc-500" role="status">Searching…</p>

    <div v-if="!query.trim() && (savedSearches.length || recentQueries.length)" class="mt-4 space-y-3">
      <div v-if="savedSearches.length">
        <p class="text-xs font-medium text-zinc-500">Saved</p>
        <ul class="mt-1 space-y-1">
          <li
            v-for="s in savedSearches"
            :key="s.id"
            class="flex items-center gap-2 rounded-md px-1 py-0.5 hover:bg-zinc-50 dark:hover:bg-zinc-900"
          >
            <button
              type="button"
              class="min-w-0 flex-1 truncate text-left text-sm"
              @click="applySaved(s)"
            >
              <span class="font-medium">{{ s.name }}</span>
              <span class="ml-2 truncate text-xs text-zinc-500">{{ s.query }}</span>
            </button>
            <HiButton variant="ghost" size="sm" @click="removeSavedSearch(s.id)">Remove</HiButton>
          </li>
        </ul>
      </div>
      <div v-if="recentQueries.length">
        <p class="text-xs font-medium text-zinc-500">Recent</p>
        <ul class="mt-1 flex flex-wrap gap-2">
          <li v-for="q in recentQueries" :key="q">
            <HiButton variant="ghost" size="sm" @click="query = q">{{ q }}</HiButton>
          </li>
        </ul>
      </div>
    </div>

    <div v-else-if="query.trim() && !loading && hits.length === 0" class="mt-4">
      <HiEmptyState title="No results" description="Try different keywords or filters." />
    </div>

    <ul v-else class="mt-3 max-h-80 divide-y divide-zinc-100 overflow-y-auto dark:divide-zinc-800">
      <li
        v-for="(hit, idx) in hits"
        :key="hit.entityType + hit.entityId"
        class="cursor-pointer px-2 py-2"
        :class="idx === selected ? 'bg-brand-matcha/40 dark:bg-zinc-800' : 'hover:bg-zinc-50 dark:hover:bg-zinc-900'"
        @click="activate(hit)"
      >
        <div class="flex items-center gap-2 text-xs text-brand-sage">
          <span>{{ SEARCH_ENTITY_LABELS[hit.entityType] ?? hit.entityType }}</span>
          <span v-if="hit.isFavorite" class="text-brand-terracotta">★</span>
        </div>
        <div class="truncate text-sm font-medium">{{ hit.title }}</div>
        <p class="text-xs text-zinc-500">{{ hit.context }}</p>
        <p class="text-xs text-zinc-600 dark:text-zinc-400" v-html="renderSnippet(hit.snippet || hit.title)" />
      </li>
    </ul>

    <p class="mt-3 text-xs text-zinc-500">
      <kbd class="rounded border border-zinc-200 px-1 dark:border-zinc-600">↑↓</kbd> navigate
      <kbd class="ml-2 rounded border border-zinc-200 px-1 dark:border-zinc-600">Enter</kbd> open
      <kbd class="ml-2 rounded border border-zinc-200 px-1 dark:border-zinc-600">Esc</kbd> close
    </p>
  </HiDialog>
</template>