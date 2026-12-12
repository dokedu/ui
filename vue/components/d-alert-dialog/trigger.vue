<script setup lang="ts">
// Wraps the element that opens the alert dialog (usually a d-button) without adding one of its own

import { AlertDialogTrigger } from "reka-ui"
</script>

<template>
  <AlertDialogTrigger as-child>
    <slot />
  </AlertDialogTrigger>
</template>
