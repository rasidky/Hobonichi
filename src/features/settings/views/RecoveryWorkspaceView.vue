<script setup lang="ts">
import { ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import * as backupApi from "@/features/backup/api/backupApi";
import type { BackupRecord, WorkspaceHealthReport } from "@/shared/types/backup";
import { useErrorStore } from "@/app/stores/error";
import HiButton from "@/shared/ui/HiButton.vue";
import HiCard from "@/shared/ui/HiCard.vue";

const errorStore = useErrorStore();
const health = ref<WorkspaceHealthReport | null>(null);
const archives = ref<BackupRecord[]>([]);
const loading = ref(false);

async function loadHealth() {
  loading.value = true;
  try {
    health.value = await backupApi.backupWorkspaceHealth();
  } catch (err) {
    errorStore.report(err, "Workspace health");
  } finally {
    loading.value = false;
  }
}

async function scanFolder() {
  const picked = await open({ directory: true, multiple: false, title: "Scan for backup archives" });
  if (!picked || Array.isArray(picked)) return;
  try {
    archives.value = await backupApi.recoveryScanDirectory(picked);
  } catch (err) {
    errorStore.report(err, "Scan backups");
  }
}

void loadHealth();
</script>

<template>
  <div class="mx-auto max-w-2xl space-y-6 p-6">
    <HiCard title="Recovery mode" description="Inspect workspace health and locate backup archives without relying on backup history alone.">
      <HiButton variant="secondary" size="sm" :loading="loading" @click="loadHealth">Run health check</HiButton>
      <pre
        v-if="health"
        class="mt-3 max-h-48 overflow-auto rounded-md border border-zinc-200 bg-zinc-50 p-3 text-xs dark:border-zinc-800 dark:bg-zinc-950"
      >{{ health }}</pre>
    </HiCard>

    <HiCard title="Find backups" description="Scan a folder for MyHobonichi-backup-*.zip archives.">
      <HiButton variant="primary" size="sm" @click="scanFolder">Choose folder to scan</HiButton>
      <ul v-if="archives.length" class="mt-3 space-y-2 text-sm">
        <li v-for="a in archives" :key="a.id" class="rounded border border-zinc-200 px-2 py-1 dark:border-zinc-800">
          {{ a.createdAt }} — {{ a.archivePath }}
        </li>
      </ul>
    </HiCard>

    <p class="text-sm text-zinc-600 dark:text-zinc-400">
      To restore, open <router-link class="text-brand-sage underline" to="/settings">Settings → Backup & recovery</router-link>,
      verify an archive, then queue restore and restart the app.
    </p>
  </div>
</template>
