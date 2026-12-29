<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import { Search, Sun, Moon, Monitor } from "@lucide/vue";
import { useUiStore } from "@/app/stores/ui";
import { useThemeStore, type ThemeMode } from "@/app/stores/theme";
import { PRIMARY_NAV, SETTINGS_PATH } from "@/shared/config/navigation";
import HiButton from "@/shared/ui/HiButton.vue";
import HiDropdown from "@/shared/ui/HiDropdown.vue";
import HiDropdownItem from "@/shared/ui/HiDropdownItem.vue";

const route = useRoute();
const ui = useUiStore();
const theme = useThemeStore();

const pageTitle = computed(() => {
  const metaTitle = route.meta.title as string | undefined;
  if (metaTitle) return metaTitle;
  const match = PRIMARY_NAV.find((n) => n.name === route.name);
  if (match) return match.title;
  if (route.path === SETTINGS_PATH) return "Settings";
  return "MyHobonichi";
});

function setTheme(mode: ThemeMode) {
  theme.setMode(mode);
}
</script>

<template>
  <header
    class="flex h-12 shrink-0 items-center justify-between gap-4 border-b border-zinc-200 bg-white px-4 dark:border-zinc-800 dark:bg-zinc-950"
  >
    <h1 class="truncate text-sm font-semibold text-zinc-900 dark:text-zinc-50">
      {{ pageTitle }}
    </h1>

    <div class="flex items-center gap-2">
      <HiButton variant="secondary" size="sm" @click="ui.openSearch()">
        <Search class="size-4" />
        <span class="hidden sm:inline">Search</span>
        <kbd
          class="hidden rounded border border-zinc-200 px-1 font-mono text-[10px] text-zinc-500 sm:inline dark:border-zinc-600"
        >
          Ctrl+K
        </kbd>
      </HiButton>

      <HiDropdown label="Theme">
        <template #default="{ close }">
          <HiDropdownItem
            @click="
              setTheme('light');
              close();
            "
          >
            <span class="flex items-center gap-2"><Sun class="size-4" /> Light</span>
          </HiDropdownItem>
          <HiDropdownItem
            @click="
              setTheme('dark');
              close();
            "
          >
            <span class="flex items-center gap-2"><Moon class="size-4" /> Dark</span>
          </HiDropdownItem>
          <HiDropdownItem
            @click="
              setTheme('system');
              close();
            "
          >
            <span class="flex items-center gap-2"><Monitor class="size-4" /> System</span>
          </HiDropdownItem>
        </template>
      </HiDropdown>
    </div>
  </header>
</template>