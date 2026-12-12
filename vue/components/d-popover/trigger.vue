<script setup lang="ts">
// Wraps the element that opens the popover (usually a d-button) without adding one of its own

import { PopoverTrigger } from "reka-ui"
</script>

<template>
  <PopoverTrigger as-child>
    <slot />
  </PopoverTrigger>
</template>
