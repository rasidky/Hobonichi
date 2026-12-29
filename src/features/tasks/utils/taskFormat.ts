import type { TaskStatus } from "@/shared/types/tasks";

export function priorityLabel(priority: number): string {
  const map: Record<number, string> = {
    0: "None",
    1: "Low",
    2: "Medium",
    3: "High",
    4: "Urgent",
  };
  return map[priority] ?? "None";
}

export function priorityClass(priority: number): string {
  if (priority >= 4) return "text-red-700 dark:text-red-400";
  if (priority === 3) return "text-orange-700 dark:text-orange-400";
  if (priority === 2) return "text-amber-700 dark:text-amber-400";
  if (priority === 1) return "text-brand-sage dark:text-zinc-400";
  return "text-zinc-400";
}

export function statusLabel(status: TaskStatus): string {
  if (status === "in_progress") return "In Progress";
  if (status === "done") return "Done";
  return "To Do";
}

export function formatDue(iso: string | null | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso.slice(0, 10);
  return d.toLocaleDateString(undefined, { month: "short", day: "numeric" });
}

export function formatRelative(iso: string | null | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  const diff = Date.now() - d.getTime();
  const mins = Math.round(diff / 60_000);
  if (mins < 1) return "just now";
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.round(mins / 60);
  if (hours < 48) return `${hours}h ago`;
  return d.toLocaleDateString();
}