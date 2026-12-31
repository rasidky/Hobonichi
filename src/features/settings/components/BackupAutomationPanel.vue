<script setup lang="ts">
import { onMounted, ref } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import * as backupApi from "@/features/backup/api/backupApi";
import type {
  BackupDestination,
  BackupRetentionPolicy,
  BackupSchedule,
  IntegrityReport,
  RetentionPreviewResult,
  WorkspaceRootConfig,
} from "@/shared/types/backup";
import { useErrorStore } from "@/app/stores/error";
import HiButton from "@/shared/ui/HiButton.vue";

const errorStore = useErrorStore();

const schedule = ref<BackupSchedule | null>(null);
const retention = ref<BackupRetentionPolicy | null>(null);
const destinations = ref<BackupDestination[]>([]);
const retentionPreview = ref<RetentionPreviewResult | null>(null);
const integrity = ref<IntegrityReport | null>(null);
const workspaceRoot = ref<WorkspaceRootConfig | null>(null);
const saving = ref(false);

async function load() {
  const overview = await backupApi.backupAutomationOverview();
  schedule.value = { ...overview.schedule };
  retention.value = { ...overview.retention };
  destinations.value = overview.destinations;
  workspaceRoot.value = await backupApi.portabilityWorkspaceRootGet();
}

async function saveSchedule() {
  if (!schedule.value) return;
  saving.value = true;
  try {
    schedule.value = await backupApi.backupScheduleUpdate({
      enabled: schedule.value.enabled,
      frequency: schedule.value.frequency,
      weekdays: schedule.value.weekdays,
      dayOfMonth: schedule.value.dayOfMonth,
      intervalHours: schedule.value.intervalHours,
      runOnExit: schedule.value.runOnExit,
      runMissedOnStartup: schedule.value.runMissedOnStartup,
      notifyOnSuccess: schedule.value.notifyOnSuccess,
      notifyOnFailure: schedule.value.notifyOnFailure,
    });
  } catch (err) {
    errorStore.report(err, "Save schedule");
  } finally {
    saving.value = false;
  }
}

async function saveRetention() {
  if (!retention.value) return;
  saving.value = true;
  try {
    retention.value = await backupApi.backupRetentionUpdate({
      enabled: retention.value.enabled,
      keepRecentCount: retention.value.keepRecentCount,
      keepDailyDays: retention.value.keepDailyDays,
      keepWeeklyWeeks: retention.value.keepWeeklyWeeks,
      keepMonthlyMonths: retention.value.keepMonthlyMonths,
      maxTotalBytes: retention.value.maxTotalBytes,
    });
  } catch (err) {
    errorStore.report(err, "Save retention");
  } finally {
    saving.value = false;
  }
}

async function addDestination() {
  const picked = await open({
    directory: true,
    multiple: false,
    title: "Backup destination folder",
  });
  if (!picked || Array.isArray(picked)) return;
  try {
    const created = await backupApi.backupDestinationsUpsert({
      path: picked,
      label: null,
      enabled: true,
      sortOrder: destinations.value.length,
    });
    destinations.value = [...destinations.value, created];
  } catch (err) {
    errorStore.report(err, "Add destination");
  }
}

async function removeDestination(id: string) {
  if (!window.confirm("Remove this backup destination?")) return;
  try {
    await backupApi.backupDestinationsDelete(id);
    destinations.value = destinations.value.filter((d) => d.id !== id);
  } catch (err) {
    errorStore.report(err, "Remove destination");
  }
}

async function previewRetention() {
  try {
    retentionPreview.value = await backupApi.backupRetentionPreview();
  } catch (err) {
    errorStore.report(err, "Retention preview");
  }
}

async function applyRetention() {
  if (!window.confirm("Delete the archives listed in the retention preview?")) return;
  try {
    await backupApi.backupRetentionApply();
    retentionPreview.value = null;
  } catch (err) {
    errorStore.report(err, "Apply retention");
  }
}

async function runIntegrity() {
  try {
    integrity.value = await backupApi.backupIntegrityReport();
  } catch (err) {
    errorStore.report(err, "Integrity report");
  }
}

async function pickWorkspaceRoot() {
  const picked = await open({
    directory: true,
    multiple: false,
    title: "New workspace folder (restart required)",
  });
  if (!picked || Array.isArray(picked)) return;
  if (
    !window.confirm(
      "Move workspace root after restart. Export/restore into the new folder first if it is empty. Continue?",
    )
  ) {
    return;
  }
  try {
    await backupApi.portabilityWorkspaceRootSet({ workspaceRoot: picked });
    workspaceRoot.value = await backupApi.portabilityWorkspaceRootGet();
    alert("Restart MyHobonichi to use the new workspace location.");
  } catch (err) {
    errorStore.report(err, "Set workspace root");
  }
}

async function resetWorkspaceRoot() {
  try {
    await backupApi.portabilityWorkspaceRootReset();
    workspaceRoot.value = await backupApi.portabilityWorkspaceRootGet();
  } catch (err) {
    errorStore.report(err, "Reset workspace root");
  }
}

onMounted(() => {
  void load().catch((err) => errorStore.report(err, "Load automation"));
});
</script>

<template>
  <div class="space-y-6 border-t border-zinc-200 pt-4 dark:border-zinc-800">
    <section>
      <h3 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">Destinations</h3>
      <ul class="mt-2 space-y-1 text-sm">
        <li
          v-for="d in destinations"
          :key="d.id"
          class="flex items-center justify-between gap-2 rounded border border-zinc-200 px-2 py-1 dark:border-zinc-800"
        >
          <span class="truncate">{{ d.label || d.path }}</span>
          <HiButton variant="ghost" size="sm" @click="removeDestination(d.id)">Remove</HiButton>
        </li>
      </ul>
      <HiButton class="mt-2" variant="secondary" size="sm" @click="addDestination">Add destination</HiButton>
    </section>

    <section v-if="schedule">
      <h3 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">Schedule</h3>
      <label class="mt-2 flex items-center gap-2 text-sm">
        <input v-model="schedule.enabled" type="checkbox" />
        Enable automatic backups while MyHobonichi is running
      </label>
      <select
        v-model="schedule.frequency"
        class="mt-2 block w-full rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-sm dark:border-zinc-700 dark:bg-zinc-900"
      >
        <option value="daily">Daily</option>
        <option value="weekdays">Selected weekdays</option>
        <option value="weekly">Weekly (Monday)</option>
        <option value="monthly">Monthly</option>
        <option value="interval">Interval since last success</option>
      </select>
      <input
        v-if="schedule.frequency === 'interval'"
        v-model.number="schedule.intervalHours"
        type="number"
        min="1"
        class="mt-2 w-full rounded-md border border-zinc-200 px-2 py-1 text-sm dark:border-zinc-700 dark:bg-zinc-900"
        placeholder="Hours between backups"
      />
      <label class="mt-2 flex items-center gap-2 text-sm">
        <input v-model="schedule.runOnExit" type="checkbox" />
        Best-effort backup when closing the app
      </label>
      <label class="flex items-center gap-2 text-sm">
        <input v-model="schedule.runMissedOnStartup" type="checkbox" />
        Run missed schedule on startup
      </label>
      <HiButton class="mt-2" variant="secondary" size="sm" :loading="saving" @click="saveSchedule">
        Save schedule
      </HiButton>
    </section>

    <section v-if="retention">
      <h3 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">Retention</h3>
      <label class="mt-2 flex items-center gap-2 text-sm">
        <input v-model="retention.enabled" type="checkbox" />
        Apply retention after successful scheduled backups
      </label>
      <div class="mt-2 grid grid-cols-2 gap-2 text-sm">
        <label>Keep recent<input v-model.number="retention.keepRecentCount" type="number" class="ml-1 w-16 rounded border px-1 dark:border-zinc-700" /></label>
        <label>Daily days<input v-model.number="retention.keepDailyDays" type="number" class="ml-1 w-16 rounded border px-1 dark:border-zinc-700" /></label>
        <label>Weekly weeks<input v-model.number="retention.keepWeeklyWeeks" type="number" class="ml-1 w-16 rounded border px-1 dark:border-zinc-700" /></label>
        <label>Monthly months<input v-model.number="retention.keepMonthlyMonths" type="number" class="ml-1 w-16 rounded border px-1 dark:border-zinc-700" /></label>
      </div>
      <HiButton class="mt-2 mr-2" variant="secondary" size="sm" :loading="saving" @click="saveRetention">
        Save retention
      </HiButton>
      <HiButton variant="ghost" size="sm" @click="previewRetention">Preview cleanup</HiButton>
      <ul v-if="retentionPreview?.items.length" class="mt-2 max-h-32 overflow-auto text-xs text-zinc-600 dark:text-zinc-400">
        <li v-for="(item, i) in retentionPreview.items" :key="i">{{ item.archivePath }} ({{ item.reason }})</li>
      </ul>
      <HiButton
        v-if="retentionPreview?.items.length"
        class="mt-2"
        variant="danger"
        size="sm"
        @click="applyRetention"
      >
        Apply retention cleanup
      </HiButton>
    </section>

    <section>
      <h3 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">Workspace integrity</h3>
      <HiButton class="mt-2" variant="secondary" size="sm" @click="runIntegrity">Run integrity report</HiButton>
      <ul v-if="integrity" class="mt-2 space-y-1 text-xs">
        <li v-for="(f, i) in integrity.findings" :key="i" :class="f.severity === 'critical' ? 'text-red-600' : 'text-zinc-600'">
          [{{ f.severity }}] {{ f.message }}
        </li>
        <li v-if="!integrity.findings.length" class="text-brand-sage">No issues reported ({{ integrity.checksPassed }} checks passed).</li>
      </ul>
    </section>

    <section v-if="workspaceRoot">
      <h3 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">Workspace location</h3>
      <p class="mt-1 text-xs text-zinc-600 dark:text-zinc-400">Current: {{ workspaceRoot.workspaceRoot }}</p>
      <div class="mt-2 flex flex-wrap gap-2">
        <HiButton variant="secondary" size="sm" @click="pickWorkspaceRoot">Choose new folder…</HiButton>
        <HiButton v-if="workspaceRoot.isOverridden" variant="ghost" size="sm" @click="resetWorkspaceRoot">
          Reset to default
        </HiButton>
      </div>
      <p class="mt-1 text-xs text-zinc-500">Use full backup/restore when moving to another PC. Changing the folder path requires restart.</p>
    </section>
  </div>
</template>
