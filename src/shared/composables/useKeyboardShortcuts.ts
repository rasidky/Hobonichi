import { onMounted, onUnmounted } from "vue";
import { useRouter } from "vue-router";
import { PRIMARY_NAV, SETTINGS_PATH } from "@/shared/config/navigation";
import { useUiStore } from "@/app/stores/ui";

function isModKey(event: KeyboardEvent) {
  return event.ctrlKey || event.metaKey;
}

export function useKeyboardShortcuts() {
  const router = useRouter();
  const ui = useUiStore();

  function onKeydown(event: KeyboardEvent) {
    if (!isModKey(event)) return;

    const key = event.key.toLowerCase();

    if (key === "k") {
      event.preventDefault();
      ui.openSearch();
      return;
    }

    if (key === "p" && event.shiftKey) {
      event.preventDefault();
      ui.openCommandPalette();
      return;
    }

    if (key === "b") {
      event.preventDefault();
      ui.toggleSidebar();
      return;
    }

    if (key === ",") {
      event.preventDefault();
      void router.push(SETTINGS_PATH);
      return;
    }

    const index = Number.parseInt(key, 10);
    if (index >= 1 && index <= PRIMARY_NAV.length) {
      event.preventDefault();
      const target = PRIMARY_NAV[index - 1];
      if (target) void router.push(target.path);
    }
  }

  onMounted(() => {
    window.addEventListener("keydown", onKeydown);
  });

  onUnmounted(() => {
    window.removeEventListener("keydown", onKeydown);
  });
}