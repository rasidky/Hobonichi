<script setup lang="ts">
import { ref, watch } from "vue";
import { FileText, Plus } from "@lucide/vue";
import * as api from "@/features/sql/api/sqlApi";
import type { SqlTemplate } from "@/shared/types/sql";
import HiButton from "@/shared/ui/HiButton.vue";
import HiDialog from "@/shared/ui/HiDialog.vue";
import { useErrorStore } from "@/app/stores/error";

const open = defineModel<boolean>({ default: false });

const emit = defineEmits<{
  created: [scriptId: string];
}>();

const errorStore = useErrorStore();
const templates = ref<SqlTemplate[]>([]);
const loading = ref(false);

async function load() {
  loading.value = true;
  try {
    templates.value = await api.listSqlTemplates();
  } catch (err) {
    errorStore.report(err, "Loading SQL templates");
  } finally {
    loading.value = false;
  }
}

watch(open, (isOpen) => {
  if (isOpen) void load();
});

async function useTemplate(id: string) {
  try {
    const detail = await api.createScriptFromTemplate(id);
    emit("created", detail.script.id);
    open.value = false;
  } catch (err) {
    errorStore.report(err, "Creating from template");
  }
}

</script>

<template>
  <HiDialog v-model="open" title="SQL templates">
    <p class="mb-3 text-sm text-zinc-500">
      Start from a starter pattern. Bodies are stored locally like any other script.
    </p>
    <p v-if="loading" class="text-sm text-zinc-500">Loading…</p>
    <ul v-else class="max-h-80 space-y-2 overflow-y-auto">
      <li
        v-for="tpl in templates"
        :key="tpl.id"
        class="flex items-start gap-3 rounded-lg border border-zinc-200 p-3 dark:border-zinc-700"
      >
        <FileText class="mt-0.5 size-4 shrink-0 text-zinc-400" aria-hidden="true" />
        <div class="min-w-0 flex-1">
          <p class="font-medium text-sm text-zinc-900 dark:text-zinc-50">{{ tpl.name }}</p>
          <p v-if="tpl.description" class="mt-0.5 text-xs text-zinc-500">{{ tpl.description }}</p>
          <p class="mt-1 text-[10px] uppercase text-zinc-400">{{ tpl.dialect }}</p>
        </div>
        <HiButton size="sm" @click="useTemplate(tpl.id)">
          <Plus class="size-3.5" />
          Use
        </HiButton>
      </li>
    </ul>
  </HiDialog>
</template>