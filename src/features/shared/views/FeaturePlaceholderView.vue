<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import { PRIMARY_NAV } from "@/shared/config/navigation";
import HiEmptyState from "@/shared/ui/HiEmptyState.vue";

const props = defineProps<{
  featureName: string;
  phaseLabel: string;
}>();

const route = useRoute();
const icon = computed(() => PRIMARY_NAV.find((n) => n.name === route.name)?.icon);
</script>

<template>
  <div class="mx-auto max-w-3xl p-6">
    <HiEmptyState
      :title="`${featureName} — coming soon`"
      :description="`This area is part of ${phaseLabel}. Navigation and layout are ready; business features are not implemented yet.`"
      :icon="icon"
    />
  </div>
</template>