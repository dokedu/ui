<script setup lang="ts">
// A heading over a group of links. d-sidebar-group renders one from its `label`; use this directly for a custom label
// row, e.g. with an action next to it.
</script>

<template>
  <div class="flex h-7.5 shrink-0 items-center gap-1 px-2.5 text-sm text-neutral-subtle">
    <slot />
  </div>
</template>
