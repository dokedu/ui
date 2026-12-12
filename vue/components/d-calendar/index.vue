<script setup lang="ts" generic="T extends DateValue">
// A month grid to pick one date from, on reka-ui's Calendar (arrow keys move by day and week, Page Up/Down by
// month). It has no surface of its own, so it sits in a card or popover. Values come from @internationalized/date.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-calendar v-model="date" :number-of-months="2" />

import { CalendarRoot, type DateValue } from "reka-ui"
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
  modelValue?: T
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
  /** Focuses the selected day, or today, when it mounts */
  initialFocus?: boolean
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
</script>

<template>
  <CalendarRoot
    v-slot="{ grid, weekDays }"
    :model-value="modelValue"
    @update:model-value="$event && emit('update:modelValue', $event as T)"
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
    prevent-deselect
    class="w-fit data-disabled:opacity-40"
  >
    <d-calendar-header />
    <div class="flex gap-4">
      <d-calendar-grid v-for="month in grid" :key="month.value.toString()" :month="month" :week-days="weekDays" />
    </div>
  </CalendarRoot>
</template>
