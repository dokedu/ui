<script setup lang="ts">
// One day cell of d-calendar-grid. A single day shows selected as a filled square. A range fills its start and end,
// and the band behind the days in between sits on the cell, so it runs on under the round ends.

import { CalendarCell, CalendarCellTrigger, RangeCalendarCell, RangeCalendarCellTrigger, type DateValue } from "reka-ui"

const { day, month, range = false } = defineProps<{ day: DateValue; month: DateValue; range?: boolean }>()

const base =
  "relative flex size-8 items-center justify-center rounded-lg text-sm text-neutral-strong tabular-nums outline-none hover:bg-tint-subtle focus-visible:ring-2 focus-visible:ring-focus data-today:font-medium data-today:not-data-selected:text-accent data-outside-view:text-neutral-weak data-disabled:pointer-events-none data-disabled:text-neutral-weak data-disabled:opacity-60 data-unavailable:pointer-events-none data-unavailable:text-neutral-weak data-unavailable:line-through"
</script>

<template>
  <RangeCalendarCell
    v-if="range"
    :date="day"
    class="p-0 first:rounded-l-lg last:rounded-r-lg has-[[data-highlighted]:not([data-outside-view])]:bg-tint has-[[data-selected]:not([data-outside-view])]:bg-tint has-data-highlighted-end:rounded-r-lg has-data-highlighted-start:rounded-l-lg has-data-selection-end:rounded-r-lg has-data-selection-start:rounded-l-lg"
  >
    <RangeCalendarCellTrigger
      :day="day"
      :month="month"
      :class="[
        base,
        'data-highlighted-end:bg-primary data-highlighted-end:text-on-primary data-highlighted-start:bg-primary data-highlighted-start:text-on-primary data-selection-end:bg-primary data-selection-end:text-on-primary data-selection-end:hover:bg-primary-strong data-selection-start:bg-primary data-selection-start:text-on-primary data-selection-start:hover:bg-primary-strong',
      ]"
    />
  </RangeCalendarCell>
  <CalendarCell v-else :date="day" class="p-0">
    <CalendarCellTrigger
      :day="day"
      :month="month"
      :class="[base, 'data-selected:bg-primary data-selected:text-on-primary data-selected:hover:bg-primary-strong']"
    />
  </CalendarCell>
</template>
