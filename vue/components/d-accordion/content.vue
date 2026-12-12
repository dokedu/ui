<script setup lang="ts">
// Animates its height from reka-ui's --reka-collapsible-content-height, which the accordion sets as well; padding
// lives on the inner element so the height can reach zero

import { AccordionContent } from "reka-ui"
</script>

<template>
  <AccordionContent
    class="overflow-hidden text-sm text-neutral-subtle motion-safe:data-[state=closed]:animate-collapse motion-safe:data-[state=open]:animate-expand"
  >
    <div class="pb-3"><slot /></div>
  </AccordionContent>
</template>
