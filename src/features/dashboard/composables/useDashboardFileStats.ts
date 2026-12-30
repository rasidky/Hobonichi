import { onMounted, ref } from "vue";
import { dashboardFileStats } from "@/features/files/api/filesApi";
import type { DashboardFileStats } from "@/shared/types/files";
import { useErrorStore } from "@/app/stores/error";

export function useDashboardFileStats() {
  const stats = ref<DashboardFileStats | null>(null);
  const loading = ref(false);
  const errorStore = useErrorStore();

  async function reload() {
    loading.value = true;
    try {
      stats.value = await dashboardFileStats();
    } catch (err) {
      errorStore.report(err, "Dashboard file stats");
    } finally {
      loading.value = false;
    }
  }

  onMounted(() => void reload());

  return { stats, loading, reload };
}