<script setup lang="ts">
// Makes its child (usually a d-button) close the alert dialog; run the action in the button's own @click

import { AlertDialogAction } from "reka-ui"
</script>

<template>
  <AlertDialogAction as-child>
    <slot />
  </AlertDialogAction>
</template>
