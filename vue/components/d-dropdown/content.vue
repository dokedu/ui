<script setup lang="ts">
import { DropdownMenuContent, DropdownMenuPortal } from "reka-ui"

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
  <DropdownMenuPortal>
    <DropdownMenuContent
      v-bind="$attrs"
      :side="side"
      :align="align"
      :side-offset="sideOffset"
      :collision-padding="8"
      class="z-50 max-h-(--reka-dropdown-menu-content-available-height) min-w-[max(12rem,var(--reka-dropdown-menu-trigger-width))] origin-(--reka-dropdown-menu-content-transform-origin) overflow-y-auto scroll-py-1 p-1 text-sm text-neutral-strong outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
    >
      <slot />
    </DropdownMenuContent>
  </DropdownMenuPortal>
</template>
