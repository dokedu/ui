<script setup lang="ts">
// Wraps the area that opens the menu on right-click, without adding an element of its own

import { ContextMenuTrigger } from "reka-ui"

const { disabled = false } = defineProps<{ disabled?: boolean }>()
</script>

<template>
  <ContextMenuTrigger as-child :disabled="disabled">
    <slot />
  </ContextMenuTrigger>
</template>
