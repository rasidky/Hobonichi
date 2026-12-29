import { defineStore } from "pinia";
import { ref } from "vue";

export interface AppErrorEntry {
  id: number;
  message: string;
  context?: string;
}

function formatError(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === "string") return err;
  if (typeof err === "object" && err !== null && "message" in err) {
    return String((err as { message: unknown }).message);
  }
  return "An unexpected error occurred.";
}

export const useErrorStore = defineStore("error", () => {
  const current = ref<AppErrorEntry | null>(null);
  let nextId = 1;

  function report(err: unknown, context?: string) {
    current.value = {
      id: nextId++,
      message: formatError(err),
      context,
    };
  }

  function clear() {
    current.value = null;
  }

  return { current, report, clear };
});