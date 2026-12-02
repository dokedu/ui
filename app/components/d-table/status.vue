<script setup lang="ts">
// Stands in for the rows: a d-empty-state while there are none, or a message when they couldn't load. Spans
// `columns` columns, so set it to the table's column count.
const { columns } = defineProps<{ columns: number }>()
defineSlots<{ default?: () => unknown }>()
</script>

<template>
  <tr data-slot="table-status">
    <td :colspan="columns" class="px-4 py-10 text-center text-neutral-subtle">
      <div role="status"><slot /></div>
    </td>
  </tr>
</template>
