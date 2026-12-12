<script setup lang="ts">
// Makes its child (usually a d-button) close the drawer

import { DialogClose } from "reka-ui"
</script>

<template>
  <DialogClose as-child>
    <slot />
  </DialogClose>
</template>
