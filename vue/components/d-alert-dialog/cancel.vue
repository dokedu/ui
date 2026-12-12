<script setup lang="ts">
// Makes its child (usually a d-button) close the alert dialog without acting. It takes the focus on open, so Enter
// never confirms by accident.

import { AlertDialogCancel } from "reka-ui"
</script>

<template>
  <AlertDialogCancel as-child>
    <slot />
  </AlertDialogCancel>
</template>
