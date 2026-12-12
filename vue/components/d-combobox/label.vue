<script setup lang="ts">
// A heading over a d-combobox-group

import { ComboboxLabel } from "reka-ui"
</script>

<template>
  <ComboboxLabel class="px-2.5 pt-1.5 pb-1 text-xs text-neutral-weak">
    <slot />
  </ComboboxLabel>
</template>
