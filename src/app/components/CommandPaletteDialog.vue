<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { Command } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useUiStore } from "@/app/stores/ui";
import HiDialog from "@/shared/ui/HiDialog.vue";
import HiInput from "@/shared/ui/HiInput.vue";
import HiEmptyState from "@/shared/ui/HiEmptyState.vue";
import { buildCommands, scoreCommand } from "@/features/command-palette/commands";

const ui = useUiStore();
const router = useRouter();
const { commandPaletteOpen } = storeToRefs(ui);

const query = ref("");
const selected = ref(0);

const commands = buildCommands();

const results = computed(() => {
  const ranked = commands
    .map((cmd) => ({ cmd, score: scoreCommand(cmd, query.value) }))
    .filter((r) => r.score > 0)
    .sort((a, b) => b.score - a.score || a.cmd.label.localeCompare(b.cmd.label));
  return ranked.map((r) => r.cmd);
});

function close() {
  ui.closeCommandPalette();
}

async function runSelected() {
  const cmd = results.value[selected.value];
  if (!cmd) return;
  close();
  await cmd.run(router);
}

function onKeydown(event: KeyboardEvent) {
  if (!commandPaletteOpen.value) return;
  if (event.key === "ArrowDown") {
    event.preventDefault();
    selected.value = Math.min(selected.value + 1, Math.max(0, results.value.length - 1));
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    selected.value = Math.max(selected.value - 1, 0);
  } else if (event.key === "Enter") {
    event.preventDefault();
    void runSelected();
  }
}

watch(commandPaletteOpen, async (open) => {
  if (open) {
    query.value = "";
    selected.value = 0;
    await nextTick();
    document.getElementById("command-palette-input")?.focus();
    window.addEventListener("keydown", onKeydown);
  } else {
    window.removeEventListener("keydown", onKeydown);
  }
});

watch(query, () => {
  selected.value = 0;
});
</script>

<template>
  <HiDialog
    v-model="commandPaletteOpen"
    title="Command palette"
    description="Jump to a section or run a workspace action."
    close-label="Close"
    @update:model-value="(v: boolean) => !v && close()"
  >
    <label class="sr-only" for="command-palette-input">Command</label>
    <div class="relative">
      <Command
        class="pointer-events-none absolute left-3 top-1/2 z-10 size-4 -translate-y-1/2 text-zinc-400"
        aria-hidden="true"
      />
      <HiInput
        id="command-palette-input"
        v-model="query"
        placeholder="Type a command…"
        autocomplete="off"
        class="pl-9"
      />
    </div>

    <ul v-if="results.length" class="mt-3 max-h-72 divide-y divide-zinc-100 overflow-y-auto dark:divide-zinc-800">
      <li
        v-for="(cmd, idx) in results"
        :key="cmd.id"
        class="cursor-pointer px-2 py-2"
        :class="idx === selected ? 'bg-brand-matcha/40 dark:bg-zinc-800' : 'hover:bg-zinc-50 dark:hover:bg-zinc-900'"
        @click="selected = idx; runSelected()"
      >
        <div class="text-sm font-medium">{{ cmd.label }}</div>
        <div class="text-xs text-zinc-500">{{ cmd.group }}</div>
      </li>
    </ul>
    <HiEmptyState v-else class="mt-4" title="No matching commands" description="Try another keyword." />

    <p class="mt-3 text-xs text-zinc-500">
      <kbd class="rounded border border-zinc-200 px-1 dark:border-zinc-600">↑↓</kbd> navigate
      <kbd class="ml-2 rounded border border-zinc-200 px-1 dark:border-zinc-600">Enter</kbd> run
    </p>
  </HiDialog>
</template>