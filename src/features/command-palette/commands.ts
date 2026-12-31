import type { Router } from "vue-router";
import { PRIMARY_NAV, SETTINGS_PATH } from "@/shared/config/navigation";
import { useUiStore } from "@/app/stores/ui";
import { useThemeStore } from "@/app/stores/theme";
import * as searchApi from "@/features/search/api/searchApi";
import { useErrorStore } from "@/app/stores/error";

export interface CommandItem {
  id: string;
  label: string;
  group: string;
  keywords: string[];
  run: (router: Router) => void | Promise<void>;
}

export function buildCommands(): CommandItem[] {
  const navCommands: CommandItem[] = PRIMARY_NAV.map((item) => ({
    id: `nav-${item.path}`,
    label: `Go to ${item.title}`,
    group: "Navigate",
    keywords: [item.title.toLowerCase(), item.path],
    run: (router) => void router.push(item.path),
  }));

  return [
    ...navCommands,
    {
      id: "today",
      label: "Go to Today workspace",
      group: "Navigate",
      keywords: ["planner", "daily", "today"],
      run: (router) => void router.push("/today"),
    },
    {
      id: "search",
      label: "Open global search",
      group: "Search",
      keywords: ["find", "ctrl+k", "query"],
      run: () => useUiStore().openSearch(),
    },
    {
      id: "reindex",
      label: "Rebuild search index",
      group: "Search",
      keywords: ["fts", "reindex", "global search"],
      run: async () => {
        const errorStore = useErrorStore();
        try {
          await searchApi.reindexAll();
        } catch (err) {
          errorStore.report(err, "Rebuild search index");
        }
      },
    },
    {
      id: "search-benchmark",
      label: "Run search benchmark",
      group: "Search",
      keywords: ["perf", "benchmark", "timing"],
      run: async () => {
        const errorStore = useErrorStore();
        try {
          const result = await searchApi.benchmarkSearch();
          const lines = result.perQueryMs.map(
            (s) => `${s.query}: ${s.durationMs.toFixed(1)} ms (${s.hitCount} hits)`,
          );
          console.info(`Search benchmark: ${result.totalMs.toFixed(0)} ms total\n${lines.join("\n")}`);
        } catch (err) {
          errorStore.report(err, "Search benchmark");
        }
      },
    },
    {
      id: "command-palette",
      label: "Open command palette",
      group: "App",
      keywords: ["ctrl+shift+p", "commands"],
      run: () => useUiStore().openCommandPalette(),
    },
    {
      id: "sidebar",
      label: "Toggle sidebar",
      group: "View",
      keywords: ["collapse", "layout"],
      run: () => useUiStore().toggleSidebar(),
    },
    {
      id: "theme",
      label: "Cycle theme (light / dark / system)",
      group: "View",
      keywords: ["dark", "light", "appearance"],
      run: () => {
        const theme = useThemeStore();
        const order = ["light", "dark", "system"] as const;
        const idx = order.indexOf(theme.mode);
        theme.setMode(order[(idx + 1) % order.length]);
      },
    },
    {
      id: "settings",
      label: "Open Settings",
      group: "App",
      keywords: ["preferences", "keyboard"],
      run: (router) => void router.push(SETTINGS_PATH),
    },
  ];
}

export function scoreCommand(cmd: CommandItem, query: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 1;
  const label = cmd.label.toLowerCase();
  if (label.startsWith(q)) return 100;
  if (label.includes(q)) return 60;
  if (cmd.keywords.some((k) => k.includes(q) || q.includes(k))) return 40;
  if (subsequenceMatch(label, q)) return 25;
  return 0;
}

function subsequenceMatch(haystack: string, needle: string): boolean {
  let i = 0;
  for (const ch of needle) {
    i = haystack.indexOf(ch, i);
    if (i === -1) return false;
    i += 1;
  }
  return true;
}