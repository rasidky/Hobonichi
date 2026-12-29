<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import HiButton from "@/shared/ui/HiButton.vue";

withDefaults(
  defineProps<{
    label?: string;
    /** Accessible name for the trigger (falls back to `label`). */
    title?: string;
  }>(),
  { label: undefined, title: undefined },
);

const open = ref(false);
const root = ref<HTMLElement | null>(null);

function toggle() {
  open.value = !open.value;
}

function close() {
  open.value = false;
}

function onDocumentClick(event: MouseEvent) {
  if (!root.value?.contains(event.target as Node)) close();
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") close();
}

onMounted(() => {
  document.addEventListener("click", onDocumentClick);
  document.addEventListener("keydown", onKeydown);
});

onUnmounted(() => {
  document.removeEventListener("click", onDocumentClick);
  document.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div ref="root" class="relative inline-block text-left">
    <slot name="trigger" :open="open" :toggle="toggle">
      <HiButton variant="secondary" size="sm" :title="title ?? label" @click.stop="toggle">
        {{ label }}
      </HiButton>
    </slot>
    <div
      v-if="open"
      class="absolute right-0 z-30 mt-1 min-w-[10rem] rounded-md border border-zinc-200 bg-white py-1 shadow-md dark:border-zinc-700 dark:bg-zinc-900"
      role="menu"
    >
      <slot :close="close" />
    </div>
  </div>
</template>
