import { onMounted, ref } from "vue";
import { tasksApi } from "@/features/tasks/api/tasksApi";
import type { DashboardTaskStats } from "@/shared/types/tasks";
import { useErrorStore } from "@/app/stores/error";

export function useDashboardTaskStats() {
  const errorStore = useErrorStore();
  const stats = ref<DashboardTaskStats | null>(null);
  const loading = ref(false);

  async function load() {
    loading.value = true;
    try {
      stats.value = await tasksApi.dashboardStats();
    } catch (err) {
      errorStore.report(err, "Dashboard tasks");
    } finally {
      loading.value = false;
    }
  }

  onMounted(() => void load());

  return { stats, loading, reload: load };
}