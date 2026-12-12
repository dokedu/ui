<script setup lang="ts">
// Wraps the link or element that opens the card on hover, without adding one of its own

import { HoverCardTrigger } from "reka-ui"
</script>

<template>
  <HoverCardTrigger as-child>
    <slot />
  </HoverCardTrigger>
</template>
