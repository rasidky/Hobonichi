import { onMounted, onUnmounted } from "vue";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import { getCurrentWindow } from "@tauri-apps/api/window";
import * as backupApi from "@/features/backup/api/backupApi";

const POLL_MS = 15 * 60 * 1000;

function uiPrefsJson() {
  const keys = [
    "hobonichi.theme",
    "hobonichi.sidebar.collapsed",
    "hobonichi.notes.mode",
    "hobonichi.notes.language",
    "hobonichi.notes.sidebar.visible",
    "hobonichi.notes.layout",
  ];
  const prefs: Record<string, string> = {};
  for (const key of keys) {
    const v = localStorage.getItem(key);
    if (v != null) prefs[key] = v;
  }
  return JSON.stringify(prefs);
}

async function maybeNotify(success: boolean, body: string) {
  try {
    let granted = await isPermissionGranted();
    if (!granted) {
      const perm = await requestPermission();
      granted = perm === "granted";
    }
    if (!granted) return;
    await sendNotification({
      title: success ? "Backup completed" : "Backup issue",
      body,
    });
  } catch {
    /* notifications unavailable */
  }
}

export function useScheduledBackups() {
  let timer: ReturnType<typeof setInterval> | null = null;

  async function poll(startup = false) {
    try {
      const result = await backupApi.backupPollScheduler(startup, uiPrefsJson());
      if (!result.ran) return;
      if (result.backups.length) {
        await maybeNotify(
          result.errors.length === 0,
          `${result.backups.length} scheduled backup(s) created.`,
        );
      }
      if (result.errors.length) {
        await maybeNotify(false, result.errors.join("; "));
      }
    } catch {
      /* non-Tauri or busy */
    }
  }

  onMounted(() => {
    void poll(true);
    timer = setInterval(() => void poll(false), POLL_MS);

    void getCurrentWindow().onCloseRequested(() => {
      void backupApi.backupRunOnExit(uiPrefsJson());
    });
  });

  onUnmounted(() => {
    if (timer) clearInterval(timer);
  });
}
