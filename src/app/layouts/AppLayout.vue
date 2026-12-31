<script setup lang="ts">
import { watch } from "vue";
import { useRoute } from "vue-router";
import AppSidebar from "@/app/components/AppSidebar.vue";
import AppTopBar from "@/app/components/AppTopBar.vue";
import AppStatusBar from "@/app/components/AppStatusBar.vue";
import AppErrorBanner from "@/app/components/AppErrorBanner.vue";
import GlobalSearchDialog from "@/app/components/GlobalSearchDialog.vue";
import CommandPaletteDialog from "@/app/components/CommandPaletteDialog.vue";
import HiLoadingOverlay from "@/shared/ui/HiLoadingOverlay.vue";
import { useKeyboardShortcuts } from "@/shared/composables/useKeyboardShortcuts";
import { useCalendarReminders } from "@/features/calendar/composables/useCalendarReminders";
import { useTaskReminders } from "@/features/tasks/composables/useTaskReminders";
import { useScheduledBackups } from "@/features/backup/composables/useScheduledBackups";
import { useUiStore } from "@/app/stores/ui";
import { storeToRefs } from "pinia";

useKeyboardShortcuts();
useTaskReminders();
useCalendarReminders();
useScheduledBackups();

const route = useRoute();
const ui = useUiStore();
const { isGlobalLoading } = storeToRefs(ui);

watch(
  () => route.meta.title,
  (title) => {
    document.title = title ? `${title} — MyHobonichi` : "MyHobonichi";
  },
  { immediate: true },
);
</script>

<template>
  <div class="flex h-full min-h-0 bg-zinc-50 dark:bg-zinc-950">
    <AppSidebar />

    <div class="relative flex min-w-0 flex-1 flex-col">
      <AppErrorBanner />
      <AppTopBar />

      <main class="relative min-h-0 flex-1 overflow-auto">
        <HiLoadingOverlay v-if="isGlobalLoading" class="!fixed inset-0 z-30" label="Working…" />
        <RouterView />
      </main>

      <AppStatusBar />
    </div>

    <GlobalSearchDialog />
    <CommandPaletteDialog />
  </div>
</template>