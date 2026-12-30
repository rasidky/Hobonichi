export type TaskRecurrencePreset = "none" | "daily" | "weekly" | "monthly";

export function recurrenceRuleFromPreset(preset: TaskRecurrencePreset): string | null {
  if (preset === "none") return null;
  return JSON.stringify({ freq: preset, interval: 1, byWeekday: [] });
}

export function recurrencePresetFromRule(rule: string | null | undefined): TaskRecurrencePreset {
  if (!rule?.trim()) return "none";
  try {
    const parsed = JSON.parse(rule) as { freq?: string };
    if (parsed.freq === "daily" || parsed.freq === "weekly" || parsed.freq === "monthly") {
      return parsed.freq;
    }
  } catch {
    /* custom rule */
  }
  return "none";
}

export const TASK_REMINDER_OPTIONS: { value: number | null; label: string }[] = [
  { value: null, label: "No reminder" },
  { value: 0, label: "At due time" },
  { value: 15, label: "15 minutes before" },
  { value: 60, label: "1 hour before" },
  { value: 1440, label: "1 day before" },
];