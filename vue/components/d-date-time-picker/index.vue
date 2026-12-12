<script setup lang="ts" generic="T extends CalendarDateTime | ZonedDateTime">
// A d-date-field with date and time segments and a calendar button. The popover holds a d-calendar and a time field
// and stays open on a pick, since the time may still change. An empty value starts from the placeholder's time,
// or 9:00. Escape closes it from the time field too, whose segments mark the key as handled.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-date-time-picker v-model="dateTime" />

import {
  type CalendarDateTime,
  getLocalTimeZone,
  Time,
  toCalendarDate,
  toCalendarDateTime,
  toTime,
  today,
  type ZonedDateTime,
} from "@internationalized/date"
import { PopoverAnchor, type DateValue, type TimeValue } from "reka-ui"
import type { Matcher } from "reka-ui/date"
import { computed } from "vue"

import DCalendar from "#/components/d-calendar/index.vue"
import DDateField from "#/components/d-date-field/index.vue"
import DDatePickerTrigger from "#/components/d-date-picker/trigger.vue"
import DDateTimePickerTimeRow from "#/components/d-date-time-picker/time-row.vue"
import DPopoverContent from "#/components/d-popover/content.vue"
import DPopover from "#/components/d-popover/index.vue"
import DTimeField from "#/components/d-time-field/index.vue"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  placeholder,
  granularity = "minute",
  hourCycle,
  minValue,
  maxValue,
  isDateUnavailable,
  weekStartsOn,
  locale,
  size = "md",
  disabled = false,
  readonly = false,
  required = false,
  name,
} = defineProps<{
  modelValue?: T
  /** The date and time the empty field steps from and the calendar opens on */
  placeholder?: DateValue
  granularity?: "hour" | "minute" | "second"
  hourCycle?: 12 | 24
  minValue?: DateValue
  maxValue?: DateValue
  isDateUnavailable?: Matcher
  weekStartsOn?: 0 | 1 | 2 | 3 | 4 | 5 | 6
  locale?: string
  size?: "md" | "sm"
  disabled?: boolean
  readonly?: boolean
  required?: boolean
  /** Submits the value with a surrounding form */
  name?: string
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
const open = defineModel<boolean>("open", { default: false })

const base = computed<CalendarDateTime | ZonedDateTime>(() => {
  if (modelValue) return modelValue
  const from = placeholder ?? today(getLocalTimeZone())
  return "hour" in from ? from : toCalendarDateTime(from, new Time(9))
})

// Typed wide: d-date-field, d-calendar and d-time-field also expose reka's own update event through their root
function update(value: DateValue | undefined) {
  if (value) emit("update:modelValue", value as T)
}
function pickDay(value: DateValue | undefined) {
  if (value) emit("update:modelValue", base.value.set({ year: value.year, month: value.month, day: value.day }) as T)
}
function setTime(value: TimeValue | undefined) {
  if (value) {
    emit("update:modelValue", base.value.set({ hour: value.hour, minute: value.minute, second: value.second }) as T)
  }
}
</script>

<template>
  <d-popover v-model:open="open">
    <PopoverAnchor as-child>
      <d-date-field
        :model-value="modelValue"
        @update:model-value="update"
        :placeholder="base"
        :granularity="granularity"
        :hour-cycle="hourCycle"
        :min-value="minValue"
        :max-value="maxValue"
        :is-date-unavailable="isDateUnavailable"
        :locale="locale"
        :size="size"
        :disabled="disabled"
        :readonly="readonly"
        :required="required"
        :name="name"
        v-bind="$attrs"
      >
        <template #trailing>
          <d-date-picker-trigger :disabled="disabled || readonly" />
        </template>
      </d-date-field>
    </PopoverAnchor>
    <d-popover-content align="end" @escape-key-down="open = false">
      <d-calendar
        :model-value="modelValue && toCalendarDate(modelValue)"
        @update:model-value="pickDay"
        :placeholder="toCalendarDate(base)"
        :min-value="minValue && toCalendarDate(minValue)"
        :max-value="maxValue && toCalendarDate(maxValue)"
        :is-date-unavailable="isDateUnavailable"
        :week-starts-on="weekStartsOn"
        :locale="locale"
        initial-focus
      />
      <d-date-time-picker-time-row>
        <d-time-field
          :model-value="modelValue && toTime(modelValue)"
          @update:model-value="setTime"
          :placeholder="toTime(base)"
          :granularity="granularity"
          :hour-cycle="hourCycle"
          :locale="locale"
          size="sm"
        />
      </d-date-time-picker-time-row>
    </d-popover-content>
  </d-popover>
</template>
