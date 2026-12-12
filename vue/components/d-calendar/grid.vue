<script setup lang="ts">
// One month of d-calendar or d-range-calendar: weekday labels and the weeks of d-calendar-day. `range` picks the
// reka parts of the root it sits in:
//   <d-calendar-grid v-for="month in grid" :key="month.value.toString()" :month="month" :week-days="weekDays" />

import {
  CalendarGrid,
  CalendarGridBody,
  CalendarGridHead,
  CalendarGridRow,
  CalendarHeadCell,
  RangeCalendarGrid,
  RangeCalendarGridBody,
  RangeCalendarGridHead,
  RangeCalendarGridRow,
  RangeCalendarHeadCell,
  type DateValue,
} from "reka-ui"
import type { Grid } from "reka-ui/date"
import { computed } from "vue"

import DCalendarDay from "#/components/d-calendar/day.vue"

const {
  month,
  weekDays,
  range = false,
} = defineProps<{
  month: Grid<DateValue>
  weekDays: string[]
  range?: boolean
}>()

const parts = computed(() =>
  range
    ? {
        grid: RangeCalendarGrid,
        head: RangeCalendarGridHead,
        body: RangeCalendarGridBody,
        row: RangeCalendarGridRow,
        headCell: RangeCalendarHeadCell,
      }
    : {
        grid: CalendarGrid,
        head: CalendarGridHead,
        body: CalendarGridBody,
        row: CalendarGridRow,
        headCell: CalendarHeadCell,
      },
)
</script>

<template>
  <component :is="parts.grid" class="border-collapse select-none">
    <component :is="parts.head">
      <component :is="parts.row" class="flex">
        <component
          :is="parts.headCell"
          v-for="day in weekDays"
          :key="day"
          class="flex h-7 w-8 items-center justify-center text-xs font-normal text-neutral-subtle"
        >
          {{ day }}
        </component>
      </component>
    </component>
    <component :is="parts.body">
      <component :is="parts.row" v-for="(week, index) in month.rows" :key="index" class="mt-0.5 flex">
        <d-calendar-day v-for="day in week" :key="day.toString()" :day="day" :month="month.value" :range="range" />
      </component>
    </component>
  </component>
</template>
