<script setup lang="ts">
// A heading over a d-select-group

import { SelectLabel } from "reka-ui"
</script>

<template>
  <SelectLabel class="px-2.5 pt-1.5 pb-1 text-xs text-neutral-weak">
    <slot />
  </SelectLabel>
</template>
