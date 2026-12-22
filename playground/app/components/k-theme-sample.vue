<script setup lang="ts">
// Preview the same page ink, background and accent as the live theme.
import { themeTokens, type ThemeColors } from "#/utils/theme-colors"
const { colors } = defineProps<{ colors?: ThemeColors }>()
const tokens = computed(() => (colors ? themeTokens(colors) : undefined))
</script>
<template>
  <span
    aria-hidden="true"
    class="inline-flex h-[21px] w-[33px] shrink-0 items-center justify-center gap-1 rounded-lg bg-layer-0 text-[11px] leading-none font-medium text-neutral ring-1 ring-neutral-subtle ring-inset select-none after:content-['Aa']"
    :style="{ backgroundColor: tokens?.['--background-color-layer-0'], color: tokens?.['--text-color-neutral'] }"
  >
    <span class="size-1.5 rounded-full bg-accent" :style="{ backgroundColor: tokens?.['--background-color-accent'] }" />
  </span>
</template>
