import { invoke } from "@tauri-apps/api/core";
import type {
  GlobalSearchInput,
  GlobalSearchResult,
  SearchIndexStatus,
} from "@/shared/types/search";

export function globalSearch(input: GlobalSearchInput) {
  return invoke<GlobalSearchResult>("global_search", { input });
}

export function reindexAll() {
  return invoke<SearchIndexStatus>("global_search_reindex");
}

export function indexStatus() {
  return invoke<SearchIndexStatus>("global_search_index_status");
}