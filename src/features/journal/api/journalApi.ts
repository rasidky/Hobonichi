import { invoke } from "@tauri-apps/api/core";
import type {
  JournalEntryDetail,
  JournalEntrySummary,
  JournalSearchHit,
  JournalTemplate,
} from "@/shared/types/journal";

export function getForDate(entryDate: string) {
  return invoke<JournalEntryDetail>("journal_get_for_date", { input: { entryDate } });
}

export function saveEntry(input: {
  id: string;
  title: string;
  body: string;
  contentHash?: string;
  tagIds: string[];
}) {
  return invoke<JournalEntryDetail>("journal_save", { input });
}

export function listEntries(fromDate?: string, toDate?: string, favoritesOnly = false) {
  return invoke<JournalEntrySummary[]>("journal_list", {
    input: { fromDate, toDate, favoritesOnly },
  });
}

export function search(query: string) {
  return invoke<JournalSearchHit[]>("journal_search", { query });
}

export function toggleFavorite(id: string) {
  return invoke<void>("journal_toggle_favorite", { id });
}

export function applyTemplate(entryId: string, templateId: string, append: boolean) {
  return invoke<JournalEntryDetail>("journal_apply_template", {
    input: { entryId, templateId, append },
  });
}

export function listTemplates() {
  return invoke<JournalTemplate[]>("journal_templates_list");
}

export function createTemplate(input: {
  name: string;
  description?: string;
  bodyTemplate: string;
  isDefaultDaily?: boolean;
}) {
  return invoke<JournalTemplate>("journal_templates_create", { input });
}

export function deleteTemplate(id: string) {
  return invoke<void>("journal_templates_delete", { id });
}