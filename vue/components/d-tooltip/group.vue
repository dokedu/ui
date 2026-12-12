<script setup lang="ts">
// Tooltips that share one delay, for a row of icon buttons: once one is open, moving to a neighbor opens it at once
// instead of waiting again.
//   <d-tooltip-group>
//     <d-tooltip content="Bold"><d-button aria-label="Bold">...</d-button></d-tooltip>
//     <d-tooltip content="Italic"><d-button aria-label="Italic">...</d-button></d-tooltip>
//   </d-tooltip-group>

import { TooltipProvider } from "reka-ui"
import { provide } from "vue"

import { tooltipGroupKey } from "#/utils/tooltip"

const { delay = 300, skipDelay = 300 } = defineProps<{
  /** Milliseconds of hovering before the first one opens */
  delay?: number
  /** Milliseconds after one closes during which the next opens at once */
  skipDelay?: number
}>()
defineSlots<{ default?: () => unknown }>()

provide(tooltipGroupKey, true)
</script>

<template>
  <TooltipProvider :delay-duration="delay" :skip-delay-duration="skipDelay">
    <slot />
  </TooltipProvider>
</template>
