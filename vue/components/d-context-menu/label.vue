<script setup lang="ts">
// A heading over a group of items

import { ContextMenuLabel } from "reka-ui"
</script>

<template>
  <ContextMenuLabel class="px-2.5 pt-1.5 pb-1 text-xs text-neutral-weak">
    <slot />
  </ContextMenuLabel>
</template>
