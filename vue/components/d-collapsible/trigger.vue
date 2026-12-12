<script setup lang="ts">
// Wraps the element that toggles the section (usually a d-button); the open state shows through data-state

import { CollapsibleTrigger } from "reka-ui"
</script>

<template>
  <CollapsibleTrigger as-child>
    <slot />
  </CollapsibleTrigger>
</template>
