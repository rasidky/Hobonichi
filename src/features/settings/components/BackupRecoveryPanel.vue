<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import * as backupApi from "@/features/backup/api/backupApi";
import {
  fullRestoreScope,
  type BackupOverview,
  type BackupProgressEvent,
  type BackupRecord,
  type RestorePreview,
  type RestoreScope,
  type WorkspaceHealthReport,
} from "@/shared/types/backup";
import { useErrorStore } from "@/app/stores/error";
import HiButton from "@/shared/ui/HiButton.vue";

const errorStore = useErrorStore();

const overview = ref<BackupOverview | null>(null);
const history = ref<BackupRecord[]>([]);
const health = ref<WorkspaceHealthReport | null>(null);
const loading = ref(false);
const progress = ref<BackupProgressEvent | null>(null);
const saveDescription = ref("");
const backupMode = ref<"full" | "incremental">("full");
const incrementalParentPath = ref<string>("");
const encryptionPassword = ref("");
const restorePreview = ref<RestorePreview | null>(null);
const restoreTarget = ref<string | null>(null);
const restorePassword = ref("");
const restoreScope = ref<RestoreScope>(fullRestoreScope());

let unlisten: UnlistenFn | null = null;

const uiPrefsJson = computed(() => {
  const keys = [
    "hobonichi.theme",
    "hobonichi.sidebar.collapsed",
    "hobonichi.notes.mode",
    "hobonichi.notes.language",
    "hobonichi.notes.sidebar.visible",
    "hobonichi.notes.layout",
  ];
  const prefs: Record<string, string> = {};
  for (const key of keys) {
    const v = localStorage.getItem(key);
    if (v != null) prefs[key] = v;
  }
  return JSON.stringify(prefs);
});

async function refresh() {
  loading.value = true;
  try {
    overview.value = await backupApi.backupOverview();
    history.value = await backupApi.backupList();
    health.value = await backupApi.backupWorkspaceHealth();
  } catch (err) {
    errorStore.report(err, "Backup status");
  } finally {
    loading.value = false;
  }
}

async function pickParentArchive() {
  const picked = await open({
    multiple: false,
    title: "Choose parent backup for incremental",
    filters: [{ name: "MyHobonichi backup", extensions: ["zip"] }],
  });
  if (picked && !Array.isArray(picked)) {
    incrementalParentPath.value = picked;
  }
}

const restoreScopeOptions: { key: keyof RestoreScope; label: string }[] = [
  { key: "database", label: "Database" },
  { key: "notes", label: "Notes files" },
  { key: "sql", label: "SQL scripts" },
  { key: "journal", label: "Journal" },
  { key: "attachments", label: "Attachments" },
  { key: "workspaceSettings", label: "Workspace settings" },
  { key: "uiPreferences", label: "UI preferences" },
];

async function backupNow() {
  if (backupMode.value === "incremental" && !incrementalParentPath.value.trim()) {
    errorStore.report(
      { code: "validation_error", message: "Choose a parent archive for incremental backup." },
      "Create backup",
    );
    return;
  }
  const picked = await open({
    directory: true,
    multiple: false,
    title: "Choose backup destination folder",
  });
  if (!picked || Array.isArray(picked)) return;

  loading.value = true;
  progress.value = { stage: "starting", filesDone: 0, bytesDone: 0 };
  try {
    const pwd = encryptionPassword.value.trim();
    await backupApi.backupCreate({
      destinationDir: picked,
      description: saveDescription.value.trim() || undefined,
      backupType: backupMode.value,
      uiPreferencesJson: uiPrefsJson.value,
      parentArchivePath:
        backupMode.value === "incremental" && incrementalParentPath.value
          ? incrementalParentPath.value
          : undefined,
      encryptionPassword: pwd.length >= 8 ? pwd : undefined,
    });
    saveDescription.value = "";
    await refresh();
  } catch (err) {
    errorStore.report(err, "Create backup");
  } finally {
    loading.value = false;
    progress.value = null;
  }
}

async function cancelBackup() {
  await backupApi.backupCancel();
}

async function verify(row: BackupRecord) {
  let password: string | undefined;
  if (row.encrypted) {
    const entered = window.prompt("Password for encrypted backup:");
    if (!entered) return;
    password = entered;
  }
  try {
    const result = await backupApi.backupVerify({
      archivePath: row.archivePath,
      decryptionPassword: password,
    });
    if (result.passed) {
      await refresh();
    } else {
      errorStore.report(
        { code: "validation_error", message: result.errors.join("\n") },
        "Backup verification",
      );
    }
  } catch (err) {
    errorStore.report(err, "Verify backup");
  }
}

async function reveal(row: BackupRecord) {
  try {
    await backupApi.backupRevealInExplorer(row.archivePath);
  } catch (err) {
    errorStore.report(err, "Reveal backup");
  }
}

async function togglePin(row: BackupRecord) {
  try {
    await backupApi.backupSetPinned(row.id, !row.pinned);
    await refresh();
  } catch (err) {
    errorStore.report(err, "Pin backup");
  }
}

async function startRestore(row: BackupRecord) {
  restoreTarget.value = row.archivePath;
  restorePreview.value = null;
  restoreScope.value = fullRestoreScope();
  restorePassword.value = row.encrypted ? restorePassword.value : "";
  try {
    await loadRestorePreview();
  } catch (err) {
    errorStore.report(err, "Restore preview");
    restoreTarget.value = null;
  }
}

async function loadRestorePreview() {
  if (!restoreTarget.value) return;
  const pwd = restorePassword.value.trim();
  try {
    restorePreview.value = await backupApi.backupRestorePreview(
      restoreTarget.value,
      pwd.length > 0 ? pwd : undefined,
    );
  } catch (err) {
    errorStore.report(err, "Restore preview");
  }
}

async function confirmRestore() {
  if (!restoreTarget.value) return;
  const hasScope = restoreScopeOptions.some((opt) => restoreScope.value[opt.key]);
  if (!hasScope) {
    errorStore.report(
      { code: "validation_error", message: "Select at least one restore scope." },
      "Restore",
    );
    return;
  }
  const ok = window.confirm(
    "This will replace your current workspace after restart. A safety backup is created first. Continue?",
  );
  if (!ok) return;
  try {
    const result = await backupApi.backupRestoreExecute({
      archivePath: restoreTarget.value,
      confirmReplace: true,
      scope: restoreScope.value,
      decryptionPassword: restorePassword.value.trim() || undefined,
    });
    restorePreview.value = null;
    restoreTarget.value = null;
    alert(`${result.message}\n\nSafety copy: ${result.safetyBackupPath ?? "(see .hobonichi/backups)"}`);
  } catch (err) {
    errorStore.report(err, "Restore");
  }
}

function formatBytes(n: number) {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

onMounted(async () => {
  await refresh();
  unlisten = await listen<BackupProgressEvent>("backup://progress", (ev) => {
    progress.value = ev.payload;
  });
});

onUnmounted(() => {
  void unlisten?.();
});
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center gap-2">
      <HiButton variant="primary" size="sm" :loading="loading" @click="backupNow">
        Backup now
      </HiButton>
      <HiButton
        v-if="progress"
        variant="secondary"
        size="sm"
        @click="cancelBackup"
      >
        Cancel
      </HiButton>
      <HiButton variant="secondary" size="sm" :loading="loading" @click="refresh">
        Refresh
      </HiButton>
    </div>

    <input
      v-model="saveDescription"
      type="text"
      placeholder="Optional description for next backup"
      class="w-full rounded-md border border-zinc-200 bg-white px-3 py-2 text-sm dark:border-zinc-700 dark:bg-zinc-900"
    />

    <div
      class="space-y-3 rounded-md border border-zinc-200 bg-white/80 p-3 text-sm dark:border-zinc-700 dark:bg-zinc-900/50"
    >
      <p class="text-xs font-semibold uppercase tracking-wide text-zinc-500">Backup options</p>
      <div class="flex flex-wrap gap-4">
        <label class="flex cursor-pointer items-center gap-2">
          <input v-model="backupMode" type="radio" value="full" class="accent-brand-forest" />
          Full backup
        </label>
        <label class="flex cursor-pointer items-center gap-2">
          <input v-model="backupMode" type="radio" value="incremental" class="accent-brand-forest" />
          Incremental
        </label>
      </div>
      <div v-if="backupMode === 'incremental'" class="flex flex-wrap items-center gap-2">
        <input
          v-model="incrementalParentPath"
          type="text"
          readonly
          placeholder="Parent archive (.zip)"
          class="min-w-0 flex-1 rounded-md border border-zinc-200 bg-zinc-50 px-3 py-2 text-sm dark:border-zinc-700 dark:bg-zinc-950"
        />
        <HiButton variant="secondary" size="sm" @click="pickParentArchive">Browse…</HiButton>
      </div>
      <div>
        <input
          v-model="encryptionPassword"
          type="password"
          autocomplete="new-password"
          placeholder="Optional encryption password (min 8 characters)"
          class="w-full rounded-md border border-zinc-200 bg-white px-3 py-2 text-sm dark:border-zinc-700 dark:bg-zinc-900"
        />
        <p class="mt-1 text-xs text-zinc-500">
          Encrypted backups require this password to verify or restore. Store it safely.
        </p>
      </div>
    </div>

    <p v-if="progress" class="text-sm text-brand-sage dark:text-brand-matcha">
      Stage: {{ progress.stage }}
    </p>

    <div
      v-if="overview"
      class="rounded-md border border-zinc-200 bg-brand-paper/50 p-3 text-sm dark:border-zinc-800 dark:bg-zinc-900/60"
    >
      <p class="text-brand-forest dark:text-brand-matcha">
        Last backup:
        <span class="font-medium">{{ overview.lastSuccessfulAt ?? "Never" }}</span>
      </p>
      <p class="text-zinc-600 dark:text-zinc-400">
        Last verified:
        {{ overview.lastVerifiedAt ?? "Not verified yet" }}
      </p>
    </div>

    <div
      v-if="health?.recoveryRecommended"
      class="rounded-md border border-amber-500/40 bg-amber-50 p-3 text-sm text-amber-900 dark:bg-amber-950/40 dark:text-amber-100"
    >
      Workspace health check recommends recovery.
      <span v-if="health.databaseError"> {{ health.databaseError }}</span>
    </div>

    <div
      v-if="restorePreview && restoreTarget"
      class="rounded-md border border-red-300 bg-red-50 p-3 text-sm dark:border-red-900 dark:bg-red-950/40"
    >
      <p class="font-medium text-red-800 dark:text-red-200">Restore preview</p>
      <p class="mt-1 text-zinc-700 dark:text-zinc-300">
        App {{ restorePreview.manifest.appVersion }} ·
        {{ restorePreview.manifest.schemaVersions?.length ?? 0 }} schema revisions ·
        ~{{ formatBytes(restorePreview.requiredBytes) }} required
      </p>
      <p
        v-if="restorePreview.incrementalChainLength > 1"
        class="mt-1 text-zinc-600 dark:text-zinc-400"
      >
        Incremental chain: {{ restorePreview.incrementalChainLength }} archive(s) will be applied.
      </p>
      <ul v-if="restorePreview.warnings.length" class="mt-2 list-disc pl-5 text-amber-800 dark:text-amber-200">
        <li v-for="(w, i) in restorePreview.warnings" :key="i">{{ w }}</li>
      </ul>
      <div
        v-if="restorePreview.requiresDecryptionPassword"
        class="mt-3 flex flex-wrap items-end gap-2"
      >
        <div class="min-w-[12rem] flex-1">
          <label class="text-xs text-zinc-600 dark:text-zinc-400">Decryption password</label>
          <input
            v-model="restorePassword"
            type="password"
            autocomplete="current-password"
            class="mt-1 w-full rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm dark:border-zinc-600 dark:bg-zinc-900"
          />
        </div>
        <HiButton variant="secondary" size="sm" :loading="loading" @click="loadRestorePreview">
          Refresh preview
        </HiButton>
      </div>
      <fieldset class="mt-3 space-y-2">
        <legend class="text-xs font-semibold uppercase tracking-wide text-zinc-600 dark:text-zinc-400">
          Restore scope
        </legend>
        <div class="flex flex-wrap gap-x-4 gap-y-1">
          <label
            v-for="opt in restoreScopeOptions"
            :key="opt.key"
            class="flex cursor-pointer items-center gap-2 text-zinc-700 dark:text-zinc-300"
          >
            <input v-model="restoreScope[opt.key]" type="checkbox" class="accent-brand-forest" />
            {{ opt.label }}
          </label>
        </div>
      </fieldset>
      <div class="mt-3 flex gap-2">
        <HiButton variant="danger" size="sm" @click="confirmRestore">Confirm restore</HiButton>
        <HiButton variant="secondary" size="sm" @click="restorePreview = null; restoreTarget = null">
          Cancel
        </HiButton>
      </div>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full text-left text-sm">
        <thead class="text-xs uppercase text-zinc-500">
          <tr>
            <th class="py-2 pr-2">Date</th>
            <th class="py-2 pr-2">Type</th>
            <th class="py-2 pr-2">Enc</th>
            <th class="py-2 pr-2">Size</th>
            <th class="py-2 pr-2">Status</th>
            <th class="py-2">Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="row in history"
            :key="row.id"
            class="border-t border-zinc-100 dark:border-zinc-800"
          >
            <td class="py-2 pr-2 whitespace-nowrap">{{ row.createdAt.slice(0, 19) }}</td>
            <td class="py-2 pr-2">{{ row.backupType }}</td>
            <td class="py-2 pr-2">{{ row.encrypted ? "Yes" : "—" }}</td>
            <td class="py-2 pr-2">{{ formatBytes(row.totalBytes) }}</td>
            <td class="py-2 pr-2">{{ row.verificationStatus }}</td>
            <td class="py-2">
              <div class="flex flex-wrap gap-1">
                <HiButton variant="ghost" size="sm" @click="verify(row)">Verify</HiButton>
                <HiButton variant="ghost" size="sm" @click="reveal(row)">Show</HiButton>
                <HiButton variant="ghost" size="sm" @click="togglePin(row)">
                  {{ row.pinned ? "Unpin" : "Pin" }}
                </HiButton>
                <HiButton variant="ghost" size="sm" @click="startRestore(row)">Restore</HiButton>
              </div>
            </td>
          </tr>
          <tr v-if="!history.length">
            <td colspan="6" class="py-4 text-center text-zinc-500">No backups recorded yet.</td>
          </tr>
        </tbody>
      </table>
    </div>

    <p class="text-xs text-zinc-500">
      Archives are portable ZIP files (optionally encrypted) with SHA-256 manifest verification. Incremental backups
      chain to a parent full backup. Restore applies on the next app start; selective restore limits which folders
      are replaced. Pre-migration safety copies live under
      <code class="text-xs">.hobonichi/backups/pre-migration</code>.
    </p>
  </div>
</template>
