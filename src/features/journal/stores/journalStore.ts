import { defineStore } from "pinia";
import { ref } from "vue";
import * as api from "@/features/journal/api/journalApi";
import { useErrorStore } from "@/app/stores/error";
import type { JournalEntryDetail, JournalTemplate } from "@/shared/types/journal";
import { addDays, localDateString } from "@/features/calendar/utils/date";

export const useJournalStore = defineStore("journal", () => {
  const errorStore = useErrorStore();
  const entryDate = ref(localDateString());
  const detail = ref<JournalEntryDetail | null>(null);
  const templates = ref<JournalTemplate[]>([]);
  const loading = ref(false);
  const saving = ref(false);
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  async function loadTemplates() {
    try {
      templates.value = await api.listTemplates();
    } catch (err) {
      errorStore.report(err, "Journal templates");
    }
  }

  async function openDate(date: string) {
    entryDate.value = date;
    loading.value = true;
    try {
      detail.value = await api.getForDate(date);
    } catch (err) {
      errorStore.report(err, "Journal");
    } finally {
      loading.value = false;
    }
  }

  function scheduleSave(title: string, body: string, tagIds: string[]) {
    if (!detail.value) return;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => void persist(title, body, tagIds), 900);
  }

  async function persist(title: string, body: string, tagIds: string[]) {
    if (!detail.value) return;
    saving.value = true;
    try {
      detail.value = await api.saveEntry({
        id: detail.value.entry.id,
        title,
        body,
        contentHash: detail.value.contentHash,
        tagIds,
      });
    } catch (err) {
      errorStore.report(err, "Journal save");
    } finally {
      saving.value = false;
    }
  }

  function prevDay() {
    void openDate(addDays(entryDate.value, -1));
  }

  function nextDay() {
    void openDate(addDays(entryDate.value, 1));
  }

  async function applyTemplate(templateId: string, append: boolean) {
    if (!detail.value) return;
    try {
      detail.value = await api.applyTemplate(detail.value.entry.id, templateId, append);
    } catch (err) {
      errorStore.report(err, "Template");
    }
  }

  return {
    entryDate,
    detail,
    templates,
    loading,
    saving,
    loadTemplates,
    openDate,
    scheduleSave,
    persist,
    prevDay,
    nextDay,
    applyTemplate,
  };
});