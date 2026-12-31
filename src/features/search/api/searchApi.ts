import { invoke } from "@tauri-apps/api/core";
import type {
  CreateSavedSearchInput,
  GlobalSearchInput,
  GlobalSearchResult,
  SavedSearch,
  SearchBenchmarkResult,
  SearchIndexStatus,
  UpdateSavedSearchInput,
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

export function listSavedSearches() {
  return invoke<SavedSearch[]>("saved_searches_list");
}

export function createSavedSearch(input: CreateSavedSearchInput) {
  return invoke<SavedSearch>("saved_searches_create", { input });
}

export function updateSavedSearch(input: UpdateSavedSearchInput) {
  return invoke<SavedSearch>("saved_searches_update", { input });
}

export function deleteSavedSearch(id: string) {
  return invoke<void>("saved_searches_delete", { id });
}

export function benchmarkSearch() {
  return invoke<SearchBenchmarkResult>("global_search_benchmark");
}