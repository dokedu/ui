<script setup lang="ts">
// Hides itself while the search matches none of its items

import { ComboboxGroup } from "reka-ui"
</script>

<template>
  <ComboboxGroup>
    <slot />
  </ComboboxGroup>
</template>
