<script setup lang="ts">
import { storeToRefs } from "pinia";
import { useThemeStore, type ThemeMode } from "@/app/stores/theme";
import { useUiStore } from "@/app/stores/ui";
import { useFoundationStatus } from "@/shared/composables/useFoundationStatus";
import HiCard from "@/shared/ui/HiCard.vue";
import HiButton from "@/shared/ui/HiButton.vue";
import BackupRecoveryPanel from "@/features/settings/components/BackupRecoveryPanel.vue";
import BackupAutomationPanel from "@/features/settings/components/BackupAutomationPanel.vue";

const theme = useThemeStore();
const { mode } = storeToRefs(theme);
const ui = useUiStore();
const { status, loading, loadStatus } = useFoundationStatus({ loadOnMount: true });

const modes: { value: ThemeMode; label: string }[] = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
  { value: "system", label: "System" },
];
</script>

<template>
  <div class="mx-auto max-w-2xl space-y-6 p-6">
    <HiCard title="Appearance" description="Stored in localStorage on this device.">
      <div class="flex flex-wrap gap-2">
        <HiButton
          v-for="m in modes"
          :key="m.value"
          :variant="mode === m.value ? 'primary' : 'secondary'"
          size="sm"
          @click="theme.setMode(m.value)"
        >
          {{ m.label }}
        </HiButton>
      </div>
    </HiCard>

    <HiCard title="Layout" description="Sidebar and window state persist between sessions.">
      <p class="text-sm text-zinc-600 dark:text-zinc-400">
        Sidebar:
        {{ ui.sidebarCollapsed ? "collapsed" : "expanded" }}
        — toggle with <kbd class="rounded border px-1 text-xs">Ctrl+B</kbd>
      </p>
    </HiCard>

    <HiCard title="Foundation (Phase 1)" description="Workspace and database diagnostics.">
      <HiButton
        variant="secondary"
        size="sm"
        :loading="loading"
        @click="loadStatus()"
      >
        Refresh status
      </HiButton>
      <pre
        v-if="status"
        class="mt-3 max-h-48 overflow-auto rounded-md border border-zinc-200 bg-zinc-50 p-3 text-xs dark:border-zinc-800 dark:bg-zinc-950"
      >{{ status }}</pre>
    </HiCard>

    <HiCard
      title="Backup & recovery"
      description="Full workspace ZIP backups, automation, integrity checks, and workspace relocation."
    >
      <BackupRecoveryPanel />
      <BackupAutomationPanel />
    </HiCard>

    <HiCard title="Keyboard shortcuts">
      <ul class="space-y-1 text-sm text-zinc-600 dark:text-zinc-400">
        <li><kbd class="font-mono text-xs">Ctrl+K</kbd> — Global search</li>
        <li><kbd class="font-mono text-xs">Ctrl+Shift+P</kbd> — Command palette</li>
        <li><kbd class="font-mono text-xs">Ctrl+B</kbd> — Toggle sidebar</li>
        <li><kbd class="font-mono text-xs">Ctrl+,</kbd> — Settings</li>
        <li><kbd class="font-mono text-xs">Ctrl+1–7</kbd> — Jump to main sections</li>
      </ul>
    </HiCard>
  </div>
</template>