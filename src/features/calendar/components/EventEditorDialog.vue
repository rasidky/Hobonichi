<script setup lang="ts">
import { reactive, watch } from "vue";
import type { CalendarCategory } from "@/shared/types/calendar";
import HiButton from "@/shared/ui/HiButton.vue";

const open = defineModel<boolean>("open", { default: false });

const props = defineProps<{
  categories: CalendarCategory[];
  initial?: {
    title?: string;
    description?: string;
    categoryId?: string;
    allDay?: boolean;
    startAt?: string;
    endAt?: string;
    location?: string;
  };
}>();

const emit = defineEmits<{
  save: [payload: {
    title: string;
    description: string;
    categoryId?: string;
    allDay: boolean;
    startAt: string;
    endAt: string;
    location: string;
    reminderMinutes?: number[];
  }];
}>();

const form = reactive({
  title: "",
  description: "",
  categoryId: "",
  allDay: true,
  startAt: "",
  endAt: "",
  location: "",
  reminderLead: "" as "" | "15" | "30" | "60",
});

watch(
  () => props.initial,
  (v) => {
    form.title = v?.title ?? "";
    form.description = v?.description ?? "";
    form.categoryId = v?.categoryId ?? "";
    form.allDay = v?.allDay ?? true;
    form.startAt = v?.startAt ?? "";
    form.endAt = v?.endAt ?? "";
    form.location = v?.location ?? "";
    form.reminderLead = "";
  },
  { immediate: true },
);

function submit() {
  const reminderMinutes =
    form.reminderLead === "" ? undefined : [Number(form.reminderLead)];
  emit("save", {
    title: form.title.trim(),
    description: form.description,
    categoryId: form.categoryId || undefined,
    allDay: form.allDay,
    startAt: form.startAt,
    endAt: form.endAt,
    location: form.location,
    reminderMinutes,
  });
  open.value = false;
}
</script>

<template>
  <dialog
    v-if="open"
    class="fixed inset-0 z-50 m-auto flex h-fit max-w-md flex-col gap-3 rounded-xl border border-hi-border bg-hi-surface p-5 shadow-xl"
    open
    @cancel.prevent="open = false"
  >
    <h2 class="text-lg font-semibold text-hi-ink">Event</h2>
    <label class="text-sm text-hi-muted">Title</label>
    <input v-model="form.title" class="hi-input" type="text" />
    <label class="text-sm text-hi-muted">Description</label>
    <textarea v-model="form.description" class="hi-input min-h-20" />
    <label class="flex items-center gap-2 text-sm">
      <input v-model="form.allDay" type="checkbox" />
      All day
    </label>
    <div class="grid grid-cols-2 gap-2">
      <div>
        <label class="text-xs text-hi-muted">Start</label>
        <input v-model="form.startAt" class="hi-input" :type="form.allDay ? 'date' : 'datetime-local'" />
      </div>
      <div>
        <label class="text-xs text-hi-muted">End</label>
        <input v-model="form.endAt" class="hi-input" :type="form.allDay ? 'date' : 'datetime-local'" />
      </div>
    </div>
    <label class="text-sm text-hi-muted">Category</label>
    <select v-model="form.categoryId" class="hi-input">
      <option value="">—</option>
      <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.name }}</option>
    </select>
    <label class="text-sm text-hi-muted">Location</label>
    <input v-model="form.location" class="hi-input" type="text" />
    <label class="text-sm text-hi-muted">Reminder</label>
    <select v-model="form.reminderLead" class="hi-input">
      <option value="">None</option>
      <option value="15">15 minutes before</option>
      <option value="30">30 minutes before</option>
      <option value="60">1 hour before</option>
    </select>
    <div class="flex justify-end gap-2 pt-2">
      <HiButton variant="ghost" @click="open = false">Cancel</HiButton>
      <HiButton :disabled="!form.title.trim()" @click="submit">Save</HiButton>
    </div>
  </dialog>
</template>