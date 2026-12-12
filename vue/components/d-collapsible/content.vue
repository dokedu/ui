<script setup lang="ts">
// Animates its height from reka-ui's --reka-collapsible-content-height; put padding on what's inside so the height
// can reach zero

import { CollapsibleContent } from "reka-ui"
</script>

<template>
  <CollapsibleContent
    class="overflow-hidden motion-safe:data-[state=closed]:animate-collapse motion-safe:data-[state=open]:animate-expand"
  >
    <slot />
  </CollapsibleContent>
</template>
