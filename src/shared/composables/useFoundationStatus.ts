import { invoke } from "@tauri-apps/api/core";
import { onMounted, ref } from "vue";
import type { FoundationStatus } from "@/shared/types/foundation";
import { useErrorStore } from "@/app/stores/error";
import { useUiStore } from "@/app/stores/ui";

export function useFoundationStatus(options?: { loadOnMount?: boolean }) {
  const loading = ref(false);
  const status = ref<FoundationStatus | null>(null);
  const errorStore = useErrorStore();
  const ui = useUiStore();

  async function loadStatus() {
    loading.value = true;
    errorStore.clear();
    ui.beginLoading();
    try {
      status.value = await invoke<FoundationStatus>("get_foundation_status");
    } catch (err) {
      status.value = null;
      errorStore.report(err, "get_foundation_status");
    } finally {
      loading.value = false;
      ui.endLoading();
    }
  }

  if (options?.loadOnMount !== false) {
    onMounted(() => {
      void loadStatus();
    });
  }

  return { loading, status, loadStatus };
}