<script setup lang="ts">
// A d-date-range-field with a calendar button: type both dates, or pick them from a d-range-calendar in a popover,
// which closes once the end is picked. The value is a `{ start, end }` pair of @internationalized/date values.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-date-range-picker v-model="range" :number-of-months="2" />

import { PopoverAnchor, type DateRange, type DateValue } from "reka-ui"
import type { Matcher } from "reka-ui/date"

import DDatePickerTrigger from "#/components/d-date-picker/trigger.vue"
import DDateRangeField from "#/components/d-date-range-field/index.vue"
import DPopoverContent from "#/components/d-popover/content.vue"
import DPopover from "#/components/d-popover/index.vue"
import DRangeCalendar from "#/components/d-range-calendar/index.vue"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  placeholder,
  minValue,
  maxValue,
  isDateUnavailable,
  numberOfMonths = 1,
  weekStartsOn,
  locale,
  size = "md",
  disabled = false,
  readonly = false,
  required = false,
  name,
} = defineProps<{
  modelValue?: DateRange
  /** The date the empty field steps from and the calendar opens on */
  placeholder?: DateValue
  minValue?: DateValue
  maxValue?: DateValue
  isDateUnavailable?: Matcher
  numberOfMonths?: number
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
const emit = defineEmits<{ "update:modelValue": [value: DateRange] }>()
const open = defineModel<boolean>("open", { default: false })

function pick(value: DateRange) {
  emit("update:modelValue", value)
  if (value.start && value.end) open.value = false
}
</script>

<template>
  <d-popover v-model:open="open">
    <PopoverAnchor as-child>
      <d-date-range-field
        :model-value="modelValue"
        @update:model-value="emit('update:modelValue', $event)"
        :placeholder="placeholder"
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
      </d-date-range-field>
    </PopoverAnchor>
    <d-popover-content align="end">
      <d-range-calendar
        :model-value="modelValue"
        @update:model-value="pick"
        :placeholder="placeholder"
        :min-value="minValue"
        :max-value="maxValue"
        :is-date-unavailable="isDateUnavailable"
        :number-of-months="numberOfMonths"
        :week-starts-on="weekStartsOn"
        :locale="locale"
        initial-focus
      />
    </d-popover-content>
  </d-popover>
</template>
