<script setup lang="ts">
// The column heads: one d-table-row of d-table-head
provide(tableSectionKey, "header")
</script>

<template>
  <thead data-slot="table-header">
    <slot />
  </thead>
</template>
