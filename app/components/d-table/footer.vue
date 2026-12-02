<script setup lang="ts">
// Totals or a summary under the rows, set off by a line
provide(tableSectionKey, "footer")
</script>

<template>
  <tfoot data-slot="table-footer">
    <slot />
  </tfoot>
</template>
