<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { FilePreview } from "@/shared/types/files";
import * as filesApi from "@/features/files/api/filesApi";
import { useErrorStore } from "@/app/stores/error";
import { formatBytes } from "@/features/files/utils/format";

const props = defineProps<{
  fileId: string | null;
  sizeBytes: number | null;
  extension: string;
  trashMode: boolean;
}>();

const errorStore = useErrorStore();
const loading = ref(false);
const preview = ref<FilePreview | null>(null);

const dataUrl = computed(() => {
  if (!preview.value?.dataBase64) return null;
  const mime = preview.value.mimeType ?? "application/octet-stream";
  return `data:${mime};base64,${preview.value.dataBase64}`;
});

watch(
  () => props.fileId,
  async (id) => {
    preview.value = null;
    if (!id || props.trashMode) return;
    loading.value = true;
    try {
      preview.value = await filesApi.previewFile(id);
    } catch (err) {
      errorStore.report(err, "File preview");
    } finally {
      loading.value = false;
    }
  },
  { immediate: true },
);
</script>

<template>
  <section
    class="flex min-h-[200px] flex-1 flex-col border-b border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-950"
  >
    <header class="flex shrink-0 items-center justify-between border-b border-zinc-100 px-3 py-2 dark:border-zinc-900">
      <span class="text-xs font-medium uppercase tracking-wide text-zinc-500">Preview</span>
      <span v-if="sizeBytes != null" class="text-[10px] text-zinc-400">{{ formatBytes(sizeBytes) }} · {{ extension || "file" }}</span>
    </header>
    <p v-if="!fileId" class="flex flex-1 items-center justify-center p-4 text-sm text-zinc-500">
      Select a file to preview.
    </p>
    <p v-else-if="loading" class="flex flex-1 items-center justify-center text-sm text-zinc-500">Loading preview…</p>
    <p v-else-if="trashMode" class="flex flex-1 items-center justify-center p-4 text-sm text-zinc-500">
      Preview is hidden while the file is in trash.
    </p>
    <p v-else-if="preview?.tooLarge" class="flex flex-1 items-center justify-center p-4 text-center text-sm text-zinc-500">
      This file is too large for in-app preview. Open it with the default application.
    </p>
    <div v-else-if="preview?.kind === 'image' && dataUrl" class="flex flex-1 items-center justify-center overflow-auto p-4">
      <img :src="dataUrl" :alt="`Preview of ${extension}`" class="max-h-full max-w-full object-contain" />
    </div>
    <iframe
      v-else-if="preview?.kind === 'pdf' && dataUrl"
      :src="dataUrl"
      class="min-h-0 flex-1 border-0"
      title="PDF preview"
    />
    <pre
      v-else-if="preview?.kind === 'text' && preview.text"
      class="min-h-0 flex-1 overflow-auto p-3 font-mono text-xs leading-relaxed text-zinc-800 dark:text-zinc-200"
    >{{ preview.text }}</pre>
    <p
      v-else-if="preview?.text"
      class="flex flex-1 items-center justify-center p-4 text-center text-sm text-zinc-500"
    >
      {{ preview.text }}
    </p>
    <p v-else class="flex flex-1 items-center justify-center p-4 text-sm text-zinc-500">
      No preview available.
    </p>
  </section>
</template>