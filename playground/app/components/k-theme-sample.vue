<script setup lang="ts">
// Preview the same page ink, background and accent as the live theme.
import { themeTokens, type ThemeColors } from "#/utils/theme-colors"
const { colors } = defineProps<{ colors?: ThemeColors }>()
const tokens = computed(() => (colors ? themeTokens(colors) : undefined))
</script>
<template>
  <span
    aria-hidden="true"
    class="inline-flex h-[21px] w-[33px] shrink-0 items-center justify-center gap-1 rounded-lg bg-layer-0 text-[11px] leading-none font-medium text-neutral shadow-[inset_0_0_0_1px_var(--shadow-ring-color)] [@media(min-resolution:2dppx)]:shadow-[inset_0_0_0_0.5px_var(--shadow-ring-thin-color)] select-none after:content-['Aa']"
    :style="{
      backgroundColor: tokens?.['--background-color-layer-0'],
      color: tokens?.['--text-color-neutral'],
      '--shadow-ring-color': tokens?.['--shadow-ring-color'],
      '--shadow-ring-thin-color': tokens?.['--shadow-ring-thin-color'],
    }"
  >
    <span class="size-1.5 rounded-full bg-accent" :style="{ backgroundColor: tokens?.['--background-color-accent'] }" />
  </span>
</template>
