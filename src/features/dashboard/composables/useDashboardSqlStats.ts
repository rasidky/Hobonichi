import { onMounted, ref } from "vue";
import { dashboardSqlStats } from "@/features/sql/api/sqlApi";
import type { DashboardSqlStats } from "@/shared/types/sql";
import { useErrorStore } from "@/app/stores/error";

export function useDashboardSqlStats() {
  const errorStore = useErrorStore();
  const stats = ref<DashboardSqlStats | null>(null);
  const loading = ref(false);

  async function load() {
    loading.value = true;
    try {
      stats.value = await dashboardSqlStats();
    } catch (err) {
      errorStore.report(err, "Dashboard SQL");
    } finally {
      loading.value = false;
    }
  }

  onMounted(() => void load());

  return { stats, loading, reload: load };
}