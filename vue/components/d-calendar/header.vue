<script setup lang="ts">
// The month heading with previous and next buttons, shared by d-calendar and d-range-calendar. `range` picks the
// reka parts of the root it sits in:
//   <d-calendar-header range />

import {
  CalendarHeader,
  CalendarHeading,
  CalendarNext,
  CalendarPrev,
  RangeCalendarHeader,
  RangeCalendarHeading,
  RangeCalendarNext,
  RangeCalendarPrev,
} from "reka-ui"

import DButton from "#/components/d-button/index.vue"
import DChevronLeft from "#icons/chevron-left"
import DChevronRight from "#icons/chevron-right"

const { range = false } = defineProps<{ range?: boolean }>()
</script>

<template>
  <component :is="range ? RangeCalendarHeader : CalendarHeader" class="mb-2 flex items-center justify-between gap-2">
    <component :is="range ? RangeCalendarPrev : CalendarPrev" as-child>
      <d-button variant="ghost" size="sm"><d-chevron-left class="size-4" /></d-button>
    </component>
    <component :is="range ? RangeCalendarHeading : CalendarHeading" class="text-sm font-medium text-neutral-strong" />
    <component :is="range ? RangeCalendarNext : CalendarNext" as-child>
      <d-button variant="ghost" size="sm"><d-chevron-right class="size-4" /></d-button>
    </component>
  </component>
</template>
