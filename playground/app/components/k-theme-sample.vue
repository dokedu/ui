<script setup lang="ts">
import type { ThemeColors } from "#/utils/theme-colors"
defineProps<{ colors?: ThemeColors }>()
</script>
<template>
  <span
    v-if="colors"
    class="flex size-5 items-center justify-center rounded-md ring-1 ring-neutral-subtle ring-inset"
    :style="{ backgroundColor: colors.background }"
  >
    <span class="size-2.5 rounded-full" :style="{ backgroundColor: colors.accent }" />
  </span>
  <d-icon-monitor v-else />
</template>
