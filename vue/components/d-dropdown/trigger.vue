<script setup lang="ts">
// Wraps the element that opens the menu (usually a d-button) without adding one of its own

import { DropdownMenuTrigger } from "reka-ui"

const { disabled = false } = defineProps<{ disabled?: boolean }>()
</script>

<template>
  <DropdownMenuTrigger as-child :disabled="disabled">
    <slot />
  </DropdownMenuTrigger>
</template>
