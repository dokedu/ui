<script setup lang="ts">
// A dividing line, on reka-ui's Separator. It's decorative unless it splits content that reads as separate groups.
// `label` puts short text in the middle of a horizontal line, e.g. "or".

import { Separator } from "reka-ui"

const {
  orientation = "horizontal",
  decorative = true,
  label,
} = defineProps<{ orientation?: "horizontal" | "vertical"; decorative?: boolean; label?: string }>()
</script>

<template>
  <div v-if="label && orientation === 'horizontal'" class="flex w-full items-center gap-3">
    <Separator decorative class="h-px flex-1 bg-tint-strong" />
    <span class="text-xs text-neutral-weak">{{ label }}</span>
    <Separator decorative class="h-px flex-1 bg-tint-strong" />
  </div>
  <Separator
    v-else
    :orientation="orientation"
    :decorative="decorative"
    class="shrink-0 bg-tint-strong"
    :class="orientation === 'horizontal' ? 'h-px w-full' : 'w-px self-stretch'"
  />
</template>
