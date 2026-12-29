<script setup lang="ts">
import { storeToRefs } from "pinia";
import { useRoute } from "vue-router";
import { useUiStore } from "@/app/stores/ui";

const route = useRoute();
const ui = useUiStore();
const { isGlobalLoading } = storeToRefs(ui);
</script>

<template>
  <footer
    class="flex h-7 shrink-0 items-center justify-between gap-2 border-t border-zinc-200 bg-zinc-100 px-3 font-mono text-[11px] text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400"
    role="status"
  >
    <span>{{ isGlobalLoading ? "Loading…" : "Ready" }}</span>
    <span class="truncate">Offline · {{ route.path }}</span>
  </footer>
</template>