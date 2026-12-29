import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";

export type ThemeMode = "light" | "dark" | "system";

const STORAGE_KEY = "hobonichi.theme";

function resolveDark(mode: ThemeMode): boolean {
  if (mode === "dark") return true;
  if (mode === "light") return false;
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

function applyDarkClass(isDark: boolean) {
  document.documentElement.classList.toggle("dark", isDark);
}

export const useThemeStore = defineStore("theme", () => {
  const mode = ref<ThemeMode>(
    (localStorage.getItem(STORAGE_KEY) as ThemeMode | null) ?? "system",
  );

  const isDark = computed(() => resolveDark(mode.value));

  watch(
    isDark,
    (value) => {
      applyDarkClass(value);
    },
    { immediate: true },
  );

  if (typeof window !== "undefined") {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    mq.addEventListener("change", () => {
      if (mode.value === "system") applyDarkClass(resolveDark("system"));
    });
  }

  function setMode(next: ThemeMode) {
    mode.value = next;
    localStorage.setItem(STORAGE_KEY, next);
  }

  function toggle() {
    setMode(isDark.value ? "light" : "dark");
  }

  return { mode, isDark, setMode, toggle };
});