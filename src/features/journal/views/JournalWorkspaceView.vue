<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { ChevronLeft, ChevronRight, Star } from "@lucide/vue";
import MarkdownEditor from "@/features/notes/components/MarkdownEditor.vue";
import MarkdownPreview from "@/features/notes/components/MarkdownPreview.vue";
import * as journalApi from "@/features/journal/api/journalApi";
import { useJournalStore } from "@/features/journal/stores/journalStore";
import * as plannerApi from "@/features/planner/api/plannerApi";
import { useRouter } from "vue-router";
import HiButton from "@/shared/ui/HiButton.vue";
import { useErrorStore } from "@/app/stores/error";

const store = useJournalStore();
const route = useRoute();
const router = useRouter();
const errorStore = useErrorStore();
const title = ref("");
const body = ref("");
const tagIds = ref<string[]>([]);

const savingLabel = computed(() => (store.saving ? "Saving…" : "Saved"));

onMounted(async () => {
  await store.loadTemplates();
  const date = route.query.date;
  const entryDate = typeof date === "string" ? date : store.entryDate;
  await store.openDate(entryDate);
});

watch(
  () => store.detail,
  (d) => {
    if (!d) return;
    title.value = d.entry.title;
    body.value = d.body;
    tagIds.value = d.tags.map((t) => t.id);
  },
  { immediate: true },
);

watch([title, body], () => store.scheduleSave(title.value, body.value, tagIds.value));

async function toggleFavorite() {
  if (!store.detail) return;
  await journalApi.toggleFavorite(store.detail.entry.id);
  await store.openDate(store.entryDate);
}

async function startReview(kind: "weekly" | "monthly") {
  try {
    const detail = await plannerApi.createReviewJournal(kind, store.entryDate);
    const entryDate = detail.entry.entryDate;
    await store.openDate(entryDate);
    void router.replace({ name: "journal", query: { date: entryDate } });
  } catch (err) {
    errorStore.report(err, "Review journal");
  }
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col bg-hi-paper dark:bg-zinc-950">
    <header class="flex flex-wrap items-center gap-2 border-b border-hi-border px-4 py-2">
      <HiButton variant="ghost" size="sm" @click="store.prevDay">
        <ChevronLeft class="size-4" />
      </HiButton>
      <input v-model="store.entryDate" type="date" class="hi-input w-40" @change="store.openDate(store.entryDate)" />
      <HiButton variant="ghost" size="sm" @click="store.nextDay">
        <ChevronRight class="size-4" />
      </HiButton>
      <input v-model="title" class="hi-input ml-2 min-w-0 flex-1 font-semibold" type="text" />
      <span class="text-xs text-hi-muted">{{ savingLabel }}</span>
      <HiButton variant="ghost" size="sm" @click="toggleFavorite">
        <Star class="size-4" :class="store.detail?.entry.isFavorite ? 'fill-hi-terracotta text-hi-terracotta' : ''" />
      </HiButton>
      <select
        class="hi-input text-sm"
        @change="(e) => store.applyTemplate((e.target as HTMLSelectElement).value, false)"
      >
        <option value="">Template…</option>
        <option v-for="t in store.templates" :key="t.id" :value="t.id">{{ t.name }}</option>
      </select>
      <HiButton variant="secondary" size="sm" @click="startReview('weekly')">Weekly review</HiButton>
      <HiButton variant="secondary" size="sm" @click="startReview('monthly')">Monthly review</HiButton>
    </header>

    <div v-if="store.loading" class="p-6 text-hi-muted">Loading journal…</div>
    <div v-else class="grid min-h-0 flex-1 grid-cols-1 md:grid-cols-2">
      <MarkdownEditor v-model="body" class="min-h-0 border-r border-hi-border" />
      <MarkdownPreview :source="body" class="min-h-0 overflow-auto p-4" />
    </div>
  </div>
</template>