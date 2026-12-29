<script setup lang="ts">
defineProps<{
  title?: string;
  description?: string;
  noPadding?: boolean;
}>();
</script>

<template>
  <section
    class="rounded-lg border border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-900/50"
  >
    <header
      v-if="title || $slots.header"
      class="border-b border-zinc-100 px-4 py-3 dark:border-zinc-800"
    >
      <slot name="header">
        <h3 v-if="title" class="text-sm font-semibold text-zinc-900 dark:text-zinc-50">
          {{ title }}
        </h3>
        <p
          v-if="description"
          class="mt-0.5 text-xs text-zinc-500 dark:text-zinc-400"
        >
          {{ description }}
        </p>
      </slot>
    </header>
    <div :class="noPadding ? '' : 'p-4'">
      <slot />
    </div>
  </section>
</template>