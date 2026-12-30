import { onMounted, onUnmounted } from "vue";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import { tasksApi } from "@/features/tasks/api/tasksApi";

const POLL_MS = 60_000;

export function useTaskReminders() {
  let timer: ReturnType<typeof setInterval> | null = null;

  async function tick() {
    try {
      const notices = await tasksApi.pollReminders();
      for (const notice of notices) {
        await sendNotification({
          title: "Task reminder",
          body: `${notice.title} is due soon (${notice.dueAt})`,
        });
      }
    } catch {
      /* offline or non-Tauri shell */
    }
  }

  onMounted(() => {
    void (async () => {
      try {
        let granted = await isPermissionGranted();
        if (!granted) {
          const perm = await requestPermission();
          granted = perm === "granted";
        }
        if (!granted) return;
        await tick();
        timer = setInterval(() => void tick(), POLL_MS);
      } catch {
        /* notifications unavailable */
      }
    })();
  });

  onUnmounted(() => {
    if (timer) clearInterval(timer);
  });
}