<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { History, RotateCcw } from "@lucide/vue";
import * as api from "@/features/sql/api/sqlApi";
import { diffLines } from "@/features/sql/utils/lineDiff";
import type { ScriptVersionDetail, ScriptVersionSummary } from "@/shared/types/sql";
import { formatRelativeTime } from "@/features/notes/utils/markdown";
import HiButton from "@/shared/ui/HiButton.vue";
import { useErrorStore } from "@/app/stores/error";

const props = defineProps<{
  scriptId: string | null;
  currentBody: string;
  open: boolean;
}>();

const emit = defineEmits<{
  restore: [];
  close: [];
}>();

const errorStore = useErrorStore();
const versions = ref<ScriptVersionSummary[]>([]);
const loading = ref(false);
const selectedId = ref<string | null>(null);
const selectedDetail = ref<ScriptVersionDetail | null>(null);

const diff = computed(() => {
  if (!selectedDetail.value) return [];
  return diffLines(selectedDetail.value.body, props.currentBody);
});

async function loadVersions() {
  if (!props.scriptId) {
    versions.value = [];
    return;
  }
  loading.value = true;
  try {
    versions.value = await api.listScriptVersions(props.scriptId);
    if (versions.value.length > 0 && !selectedId.value) {
      selectedId.value = versions.value[0].id;
    }
  } catch (err) {
    errorStore.report(err, "Loading script versions");
  } finally {
    loading.value = false;
  }
}

async function loadDetail(id: string) {
  try {
    selectedDetail.value = await api.getScriptVersion(id);
  } catch (err) {
    errorStore.report(err, "Loading version");
  }
}

watch(
  () => [props.scriptId, props.open] as const,
  ([id, open]) => {
    if (!open || !id) return;
    selectedId.value = null;
    selectedDetail.value = null;
    void loadVersions();
  },
  { immediate: true },
);

watch(selectedId, (id) => {
  if (id) void loadDetail(id);
  else selectedDetail.value = null;
});

async function restoreSelected() {
  if (!props.scriptId || !selectedId.value) return;
  try {
    await api.restoreScriptVersion(props.scriptId, selectedId.value);
    emit("restore");
    emit("close");
  } catch (err) {
    errorStore.report(err, "Restoring version");
  }
}
</script>

<template>
  <div
    v-if="open"
    class="border-t border-zinc-200 bg-zinc-50 dark:border-zinc-800 dark:bg-zinc-900/50"
  >
    <header class="flex items-center justify-between gap-2 px-4 py-2">
      <div class="flex items-center gap-2 text-sm font-medium text-zinc-800 dark:text-zinc-100">
        <History class="size-4" aria-hidden="true" />
        Version history
      </div>
      <button type="button" class="text-xs text-zinc-500 underline" @click="emit('close')">
        Close
      </button>
    </header>
    <p v-if="loading" class="px-4 pb-3 text-xs text-zinc-500">Loading…</p>
    <div v-else-if="versions.length === 0" class="px-4 pb-3 text-xs text-zinc-500">
      Saves will appear here after you edit this script.
    </div>
    <div v-else class="grid gap-2 px-4 pb-3 lg:grid-cols-[200px_1fr]">
      <ul class="max-h-48 space-y-0.5 overflow-y-auto text-xs lg:max-h-64">
        <li v-for="v in versions" :key="v.id">
          <button
            type="button"
            class="w-full rounded px-2 py-1 text-left"
            :class="
              selectedId === v.id
                ? 'bg-white font-medium shadow-sm dark:bg-zinc-950'
                : 'hover:bg-zinc-200/60 dark:hover:bg-zinc-800'
            "
            @click="selectedId = v.id"
          >
            <span class="block truncate">{{ v.title }}</span>
            <span class="text-[10px] text-zinc-500">
              {{ formatRelativeTime(v.createdAt) }}
            </span>
          </button>
        </li>
      </ul>
      <div class="min-h-0">
        <div v-if="selectedDetail" class="mb-2 flex flex-wrap items-center gap-2">
          <HiButton size="sm" variant="secondary" @click="restoreSelected">
            <RotateCcw class="size-3.5" />
            Restore this version
          </HiButton>
          <span class="text-xs text-zinc-500">Diff vs current editor</span>
        </div>
        <pre
          v-if="selectedDetail"
          class="max-h-48 overflow-auto rounded border border-zinc-200 bg-white p-2 font-mono text-[11px] leading-relaxed dark:border-zinc-700 dark:bg-zinc-950 lg:max-h-64"
        ><code><span
          v-for="(line, idx) in diff"
          :key="idx"
          class="block"
          :class="{
            'bg-red-100/80 text-red-900 dark:bg-red-950/50 dark:text-red-200': line.kind === 'remove',
            'bg-emerald-100/80 text-emerald-900 dark:bg-emerald-950/50 dark:text-emerald-200': line.kind === 'add',
            'text-zinc-600 dark:text-zinc-400': line.kind === 'same',
          }"
        >{{ line.kind === 'remove' ? '- ' : line.kind === 'add' ? '+ ' : '  ' }}{{ line.text }}</span></code></pre>
      </div>
    </div>
  </div>
</template>