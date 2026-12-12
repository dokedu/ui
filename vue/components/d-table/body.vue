<script setup lang="ts">
// The data rows. A d-table-head in here becomes its row's heading (scope="row").

import { provide } from "vue"

import { tableSectionKey } from "#/utils/table"

provide(tableSectionKey, "body")
</script>

<template>
  <tbody data-slot="table-body">
    <slot />
  </tbody>
</template>
