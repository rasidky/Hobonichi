import { onMounted, onUnmounted } from "vue";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import * as calendarApi from "@/features/calendar/api/calendarApi";
import { localDateString } from "@/features/calendar/utils/date";

const POLL_MS = 60_000;

export function useCalendarReminders() {
  let timer: ReturnType<typeof setInterval> | null = null;

  async function tick() {
    try {
      const now = new Date().toISOString();
      const notices = await calendarApi.pollReminders({
        clientNowIso: now,
        localDate: localDateString(),
      });
      for (const notice of notices) {
        await sendNotification({
          title: "Calendar reminder",
          body: `${notice.title} starts at ${notice.startAt.slice(0, 16)}`,
        });
      }
    } catch {
      /* offline or non-Tauri */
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