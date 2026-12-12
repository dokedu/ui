<script setup lang="ts">
// Makes its child (usually a d-button) close the popover

import { PopoverClose } from "reka-ui"
</script>

<template>
  <PopoverClose as-child>
    <slot />
  </PopoverClose>
</template>
