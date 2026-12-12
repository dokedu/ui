<script setup lang="ts">
// Totals or a summary under the rows, set off by a line

import { provide } from "vue"

import { tableSectionKey } from "#/utils/table"

provide(tableSectionKey, "footer")
</script>

<template>
  <tfoot data-slot="table-footer">
    <slot />
  </tfoot>
</template>
