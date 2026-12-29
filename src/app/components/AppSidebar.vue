<script setup lang="ts">
import { storeToRefs } from "pinia";
import { PanelLeftClose, PanelLeft, Settings } from "@lucide/vue";
import { PRIMARY_NAV, SETTINGS_PATH } from "@/shared/config/navigation";
import { useUiStore } from "@/app/stores/ui";
import HiButton from "@/shared/ui/HiButton.vue";

const ui = useUiStore();
const { sidebarCollapsed } = storeToRefs(ui);
</script>

<template>
  <aside
    class="flex shrink-0 flex-col border-r border-zinc-200 bg-zinc-50 dark:border-zinc-800 dark:bg-zinc-900/90"
    :class="sidebarCollapsed ? 'w-14' : 'w-56'"
    :aria-label="sidebarCollapsed ? 'Collapsed navigation' : 'Main navigation'"
  >
    <header
      class="flex h-12 items-center border-b border-zinc-200 px-2 dark:border-zinc-800"
      :class="sidebarCollapsed ? 'justify-center' : 'justify-between gap-2 px-3'"
    >
      <span
        v-if="!sidebarCollapsed"
        class="truncate text-sm font-semibold tracking-tight"
      >
        Hobonichi
      </span>
      <HiButton
        variant="ghost"
        size="sm"
        class="!px-2"
        :title="sidebarCollapsed ? 'Expand sidebar (Ctrl+B)' : 'Collapse sidebar (Ctrl+B)'"
        @click="ui.toggleSidebar()"
      >
        <PanelLeftClose v-if="!sidebarCollapsed" class="size-4" />
        <PanelLeft v-else class="size-4" />
      </HiButton>
    </header>

    <nav class="flex-1 space-y-0.5 p-2" aria-label="Sections">
      <RouterLink
        v-for="item in PRIMARY_NAV"
        :key="item.name"
        :to="item.path"
        class="flex items-center gap-2 rounded-md text-sm font-medium text-zinc-600 transition hover:bg-zinc-200/80 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-50"
        :class="[
          sidebarCollapsed ? 'justify-center px-2 py-2' : 'px-3 py-2',
        ]"
        active-class="!bg-zinc-200 !text-zinc-900 dark:!bg-zinc-800 dark:!text-zinc-50"
        :title="sidebarCollapsed ? `${item.title} (Ctrl+${item.shortcutIndex})` : undefined"
      >
        <component :is="item.icon" class="size-4 shrink-0" aria-hidden="true" />
        <span v-if="!sidebarCollapsed" class="truncate">{{ item.title }}</span>
        <span
          v-if="!sidebarCollapsed"
          class="ml-auto font-mono text-[10px] text-zinc-400"
        >
          {{ item.shortcutIndex }}
        </span>
      </RouterLink>
    </nav>

    <footer class="border-t border-zinc-200 p-2 dark:border-zinc-800">
      <RouterLink
        :to="SETTINGS_PATH"
        class="flex items-center gap-2 rounded-md px-3 py-2 text-sm text-zinc-600 transition hover:bg-zinc-200/80 dark:text-zinc-400 dark:hover:bg-zinc-800"
        :class="sidebarCollapsed ? 'justify-center px-2' : ''"
        active-class="!bg-zinc-200 dark:!bg-zinc-800"
        title="Settings (Ctrl+,)"
      >
        <Settings class="size-4 shrink-0" />
        <span v-if="!sidebarCollapsed">Settings</span>
      </RouterLink>
    </footer>
  </aside>
</template>