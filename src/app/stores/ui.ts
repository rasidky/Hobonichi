import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";

const SIDEBAR_KEY = "hobonichi.sidebar.collapsed";

export const useUiStore = defineStore("ui", () => {
  const sidebarCollapsed = ref(
    localStorage.getItem(SIDEBAR_KEY) === "true",
  );
  const searchOpen = ref(false);
  const commandPaletteOpen = ref(false);
  const loadingCount = ref(0);

  const isGlobalLoading = computed(() => loadingCount.value > 0);

  watch(sidebarCollapsed, (value) => {
    localStorage.setItem(SIDEBAR_KEY, value ? "true" : "false");
  });

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
  }

  function setSidebarCollapsed(collapsed: boolean) {
    sidebarCollapsed.value = collapsed;
  }

  function openSearch() {
    searchOpen.value = true;
  }

  function closeSearch() {
    searchOpen.value = false;
  }

  function openCommandPalette() {
    commandPaletteOpen.value = true;
  }

  function closeCommandPalette() {
    commandPaletteOpen.value = false;
  }

  function beginLoading() {
    loadingCount.value += 1;
  }

  function endLoading() {
    loadingCount.value = Math.max(0, loadingCount.value - 1);
  }

  return {
    sidebarCollapsed,
    searchOpen,
    commandPaletteOpen,
    isGlobalLoading,
    toggleSidebar,
    setSidebarCollapsed,
    openSearch,
    closeSearch,
    openCommandPalette,
    closeCommandPalette,
    beginLoading,
    endLoading,
  };
});