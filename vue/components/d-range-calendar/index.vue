<script setup lang="ts">
// A month grid to pick a start and an end date from, on reka-ui's RangeCalendar: the first click sets the start, the
// second the end. It has no surface of its own, so it sits in a card or popover.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-range-calendar v-model="range" :number-of-months="2" />

import { RangeCalendarRoot, type DateRange, type DateValue } from "reka-ui"
import type { Matcher } from "reka-ui/date"

import DCalendarGrid from "#/components/d-calendar/grid.vue"
import DCalendarHeader from "#/components/d-calendar/header.vue"

const {
  modelValue,
  placeholder,
  minValue,
  maxValue,
  isDateUnavailable,
  isDateDisabled,
  numberOfMonths = 1,
  weekStartsOn,
  locale,
  disabled = false,
  readonly = false,
  initialFocus = false,
} = defineProps<{
  modelValue?: DateRange
  /** The date whose month shows while nothing is selected */
  placeholder?: DateValue
  minValue?: DateValue
  maxValue?: DateValue
  isDateUnavailable?: Matcher
  isDateDisabled?: Matcher
  numberOfMonths?: number
  weekStartsOn?: 0 | 1 | 2 | 3 | 4 | 5 | 6
  locale?: string
  disabled?: boolean
  readonly?: boolean
  /** Focuses the start day, or today, when it mounts */
  initialFocus?: boolean
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: DateRange] }>()
</script>

<template>
  <RangeCalendarRoot
    v-slot="{ grid, weekDays }"
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', $event)"
    :default-placeholder="placeholder"
    :min-value="minValue"
    :max-value="maxValue"
    :is-date-unavailable="isDateUnavailable"
    :is-date-disabled="isDateDisabled"
    :number-of-months="numberOfMonths"
    :week-starts-on="weekStartsOn"
    :locale="locale"
    :disabled="disabled"
    :readonly="readonly"
    :initial-focus="initialFocus"
    weekday-format="short"
    fixed-weeks
    class="w-fit data-disabled:opacity-40"
  >
    <d-calendar-header range />
    <div class="flex gap-4">
      <d-calendar-grid v-for="month in grid" :key="month.value.toString()" :month="month" :week-days="weekDays" range />
    </div>
  </RangeCalendarRoot>
</template>
