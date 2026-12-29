<script setup lang="ts">
import type { Component } from "vue";

defineProps<{
  title: string;
  description?: string;
  icon?: Component;
}>();
</script>

<template>
  <div
    class="flex flex-col items-center justify-center rounded-lg border border-dashed border-zinc-200 px-6 py-12 text-center dark:border-zinc-700"
  >
    <component
      :is="icon"
      v-if="icon"
      class="mb-3 size-10 text-zinc-300 dark:text-zinc-600"
      stroke-width="1.5"
      aria-hidden="true"
    />
    <p class="text-sm font-medium text-zinc-800 dark:text-zinc-200">{{ title }}</p>
    <p
      v-if="description"
      class="mt-1 max-w-sm text-xs text-zinc-500 dark:text-zinc-400"
    >
      {{ description }}
    </p>
    <div v-if="$slots.actions" class="mt-4 flex gap-2">
      <slot name="actions" />
    </div>
  </div>
</template>