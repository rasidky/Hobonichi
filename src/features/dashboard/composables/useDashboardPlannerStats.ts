import { onMounted, ref } from "vue";
import { dashboardPlannerStats } from "@/features/planner/api/plannerApi";
import { localDateString } from "@/features/calendar/utils/date";
import type { DashboardPlannerStats } from "@/shared/types/planner";
import { useErrorStore } from "@/app/stores/error";

export function useDashboardPlannerStats() {
  const stats = ref<DashboardPlannerStats | null>(null);
  const loading = ref(false);
  const errorStore = useErrorStore();

  async function reload() {
    loading.value = true;
    try {
      stats.value = await dashboardPlannerStats(localDateString());
    } catch (err) {
      errorStore.report(err, "Dashboard planner stats");
    } finally {
      loading.value = false;
    }
  }

  onMounted(() => void reload());

  return { stats, loading, reload };
}