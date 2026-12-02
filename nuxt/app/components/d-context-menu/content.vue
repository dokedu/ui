<script setup lang="ts">
import { ContextMenuContent, ContextMenuPortal } from "reka-ui"

// The root is a portal, so class and other attributes go on the panel instead
defineOptions({ inheritAttrs: false })
</script>

<template>
  <ContextMenuPortal>
    <ContextMenuContent
      v-bind="$attrs"
      :collision-padding="8"
      class="z-50 max-h-(--reka-context-menu-content-available-height) min-w-48 origin-(--reka-context-menu-content-transform-origin) overflow-y-auto scroll-py-1 p-1 text-sm text-neutral-strong outline-none rounded-xl material-lg motion-safe:data-[state=closed]:animate-pop-out motion-safe:data-[state=open]:animate-pop-in"
    >
      <slot />
    </ContextMenuContent>
  </ContextMenuPortal>
</template>
