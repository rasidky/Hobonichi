<script setup lang="ts">
import { onMounted, onUnmounted, watch } from "vue";
import HiButton from "@/shared/ui/HiButton.vue";

const open = defineModel<boolean>({ default: false });

defineProps<{
  title: string;
  description?: string;
  closeLabel?: string;
}>();

function onBackdropClick() {
  open.value = false;
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") open.value = false;
}

watch(open, (value) => {
  document.body.style.overflow = value ? "hidden" : "";
});

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
  document.body.style.overflow = "";
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-start justify-center p-4 pt-[12vh] sm:pt-[15vh]"
    >
      <div
        class="absolute inset-0 bg-zinc-900/40 dark:bg-black/60"
        aria-hidden="true"
        @click="onBackdropClick"
      />
      <div
        role="dialog"
        aria-modal="true"
        :aria-labelledby="'dialog-title-' + title.replace(/\s/g, '-')"
        class="relative w-full max-w-lg rounded-lg border border-zinc-200 bg-white shadow-lg dark:border-zinc-700 dark:bg-zinc-900"
      >
        <header class="border-b border-zinc-100 px-4 py-3 dark:border-zinc-800">
          <h2
            :id="'dialog-title-' + title.replace(/\s/g, '-')"
            class="text-sm font-semibold text-zinc-900 dark:text-zinc-50"
          >
            {{ title }}
          </h2>
          <p
            v-if="description"
            class="mt-1 text-xs text-zinc-500 dark:text-zinc-400"
          >
            {{ description }}
          </p>
        </header>
        <div class="p-4">
          <slot />
        </div>
        <footer
          v-if="$slots.footer"
          class="flex justify-end gap-2 border-t border-zinc-100 px-4 py-3 dark:border-zinc-800"
        >
          <slot name="footer" />
        </footer>
        <footer
          v-else
          class="flex justify-end border-t border-zinc-100 px-4 py-3 dark:border-zinc-800"
        >
          <HiButton variant="secondary" size="sm" @click="open = false">
            {{ closeLabel ?? "Close" }}
          </HiButton>
        </footer>
      </div>
    </div>
  </Teleport>
</template>