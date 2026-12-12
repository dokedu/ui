<script setup lang="ts">
// The column heads: one d-table-row of d-table-head

import { provide } from "vue"

import { tableSectionKey } from "#/utils/table"

provide(tableSectionKey, "header")
</script>

<template>
  <thead data-slot="table-header">
    <slot />
  </thead>
</template>
