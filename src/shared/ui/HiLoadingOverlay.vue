<script setup lang="ts">
defineProps<{
  label?: string;
}>();
</script>

<template>
  <div
    class="absolute inset-0 z-10 flex items-center justify-center rounded-lg bg-white/70 dark:bg-zinc-950/70"
    role="status"
    aria-live="polite"
  >
    <div class="flex items-center gap-2 text-sm text-zinc-600 dark:text-zinc-300">
      <span
        class="size-4 animate-spin rounded-full border-2 border-zinc-400 border-t-transparent"
        aria-hidden="true"
      />
      {{ label ?? "Loading…" }}
    </div>
  </div>
</template>