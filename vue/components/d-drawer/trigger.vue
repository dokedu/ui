<script setup lang="ts">
// Wraps the element that opens the drawer (usually a d-button) without adding one of its own

import { DialogTrigger } from "reka-ui"
</script>

<template>
  <DialogTrigger as-child>
    <slot />
  </DialogTrigger>
</template>
