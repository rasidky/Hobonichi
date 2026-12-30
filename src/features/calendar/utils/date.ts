export function localDateString(d = new Date()): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

export function addDays(dateStr: string, delta: number): string {
  const [y, m, d] = dateStr.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + delta);
  return localDateString(dt);
}

export function startOfMonth(dateStr: string): string {
  return `${dateStr.slice(0, 7)}-01`;
}

export function endOfMonth(dateStr: string): string {
  const [y, m] = dateStr.split("-").map(Number);
  const last = new Date(y, m, 0).getDate();
  return `${dateStr.slice(0, 7)}-${String(last).padStart(2, "0")}`;
}

export function monthRange(anchor: string): { start: string; end: string } {
  const start = startOfMonth(anchor);
  const gridStart = addDays(start, -new Date(start).getDay());
  const endMonth = endOfMonth(anchor);
  const gridEnd = addDays(endMonth, 6 - new Date(endMonth).getDay());
  return { start: gridStart, end: gridEnd };
}

export function weekRange(anchor: string, firstDay: 0 | 1): { start: string; end: string } {
  const [y, m, d] = anchor.split("-").map(Number);
  const dt = new Date(y, m - 1, d);
  let dow = dt.getDay();
  if (firstDay === 1) dow = (dow + 6) % 7;
  const start = addDays(anchor, -dow);
  const end = addDays(start, 6);
  return { start, end };
}