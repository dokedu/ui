<script setup lang="ts">
// The calendar button at the end of a picker's field, opening its popover. Shared by d-date-picker,
// d-date-range-picker and d-date-time-picker:
//   <d-popover><d-date-field><template #trailing><d-date-picker-trigger /></template></d-date-field>…</d-popover>

import DButton from "#/components/d-button/index.vue"
import DPopoverTrigger from "#/components/d-popover/trigger.vue"
import DIconCalendar from "#icons/calendar"

const { disabled = false } = defineProps<{ disabled?: boolean }>()
</script>

<template>
  <d-popover-trigger>
    <d-button variant="ghost" size="inline" :disabled="disabled" aria-label="Open calendar">
      <template #leading><d-icon-calendar /></template>
    </d-button>
  </d-popover-trigger>
</template>
