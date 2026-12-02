<script setup lang="ts">
import { HoverCardContent, HoverCardPortal } from "reka-ui"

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
  <HoverCardPortal>
    <HoverCardContent
      v-bind="$attrs"
      :side="side"
      :align="align"
      :side-offset="sideOffset"
      :collision-padding="8"
      class="z-50 w-72 max-w-(--reka-hover-card-content-available-width) origin-(--reka-hover-card-content-transform-origin) p-3 text-sm text-neutral outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
    >
      <slot />
    </HoverCardContent>
  </HoverCardPortal>
</template>
