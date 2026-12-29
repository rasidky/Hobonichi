<script setup lang="ts">
import { ref, watch } from "vue";
import { Search } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useUiStore } from "@/app/stores/ui";
import HiDialog from "@/shared/ui/HiDialog.vue";
import HiInput from "@/shared/ui/HiInput.vue";
import HiEmptyState from "@/shared/ui/HiEmptyState.vue";

const ui = useUiStore();
const { searchOpen } = storeToRefs(ui);
const query = ref("");

watch(searchOpen, (open) => {
  if (!open) query.value = "";
});
</script>

<template>
  <HiDialog
    v-model="searchOpen"
    title="Search"
    description="Global search placeholder (Phase 7). Indexed notes, tasks, and SQL scripts will appear here."
    close-label="Close"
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
        placeholder="Search notes, tasks, SQL… (mock)"
        autocomplete="off"
      />
    </div>
    <p class="mt-3 text-xs text-zinc-500 dark:text-zinc-400">
      Try typing anything — results are not connected yet. Shortcut:
      <kbd class="rounded border border-zinc-200 px-1 dark:border-zinc-600">Ctrl+K</kbd>
    </p>
    <div v-if="query.length > 0" class="mt-4">
      <HiEmptyState
        title="No results"
        description="Search indexing is not implemented in Phase 2."
      />
    </div>
  </HiDialog>
</template>