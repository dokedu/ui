<script setup lang="ts">
import { PopoverContent, PopoverPortal } from "reka-ui"

// The root is a portal, so class and other attributes go on the panel instead
defineOptions({ inheritAttrs: false })

const {
  side = "bottom",
  align = "start",
  sideOffset = 6,
} = defineProps<{
  side?: "top" | "right" | "bottom" | "left"
  align?: "start" | "center" | "end"
  sideOffset?: number
}>()
</script>

<template>
  <PopoverPortal>
    <PopoverContent
      v-bind="$attrs"
      :side="side"
      :align="align"
      :side-offset="sideOffset"
      :collision-padding="8"
      class="z-50 max-h-(--reka-popover-content-available-height) max-w-(--reka-popover-content-available-width) origin-(--reka-popover-content-transform-origin) overflow-y-auto p-3 text-sm text-neutral outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
    >
      <slot />
    </PopoverContent>
  </PopoverPortal>
</template>
