import type { Router } from "vue-router";
import type { GlobalSearchHit } from "@/shared/types/search";

const RECENT_KEY = "hobonichi.search.recent";
const RECENT_ENTITIES_KEY = "hobonichi.search.recent_entities";

export function pushRecentQuery(query: string) {
  const q = query.trim();
  if (!q) return;
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    const list: string[] = raw ? JSON.parse(raw) : [];
    const next = [q, ...list.filter((x) => x !== q)].slice(0, 8);
    localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    /* ignore */
  }
}

export function readRecentQueries(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

export function pushRecentEntity(hit: GlobalSearchHit) {
  try {
    const raw = localStorage.getItem(RECENT_ENTITIES_KEY);
    const list: GlobalSearchHit[] = raw ? JSON.parse(raw) : [];
    const next = [
      hit,
      ...list.filter((x) => x.entityType !== hit.entityType || x.entityId !== hit.entityId),
    ].slice(0, 12);
    localStorage.setItem(RECENT_ENTITIES_KEY, JSON.stringify(next));
  } catch {
    /* ignore */
  }
}

export function openSearchHit(router: Router, hit: GlobalSearchHit) {
  pushRecentEntity(hit);
  switch (hit.entityType) {
    case "note":
      void router.push({ name: "notes", query: { note: hit.entityId } });
      break;
    case "task":
      void router.push({ name: "tasks", query: { task: hit.entityId } });
      break;
    case "sql":
      void router.push({ name: "sql-scripts", query: { script: hit.entityId } });
      break;
    case "file":
      void router.push({ name: "files", query: { file: hit.entityId } });
      break;
    case "journal":
      void router.push({ name: "journal", query: { date: hit.context.replace(/^Journal · /, "") } });
      break;
    case "event":
      void router.push({ name: "calendar", query: { event: hit.entityId } });
      break;
    case "project":
      void router.push({ name: "tasks", query: { project: hit.entityId } });
      break;
    default:
      void router.push({ name: "dashboard" });
  }
}