<script setup lang="ts">
import { storeToRefs } from "pinia";
import { X } from "@lucide/vue";
import { useErrorStore } from "@/app/stores/error";
import HiButton from "@/shared/ui/HiButton.vue";

const errorStore = useErrorStore();
const { current } = storeToRefs(errorStore);
</script>

<template>
  <div
    v-if="current"
    role="alert"
    class="flex items-start justify-between gap-3 border-b border-red-200 bg-red-50 px-4 py-2 text-sm text-red-900 dark:border-red-900 dark:bg-red-950/50 dark:text-red-100"
  >
    <p>
      <span class="font-medium">{{ current.context ?? "Error" }}</span>
      <span class="ml-2 font-normal opacity-90">{{ current.message }}</span>
    </p>
    <HiButton variant="ghost" size="sm" class="shrink-0 !px-1" @click="errorStore.clear()">
      <X class="size-4" aria-label="Dismiss" />
    </HiButton>
  </div>
</template>