<script setup lang="ts" generic="T extends DateValue">
// A d-date-field with a calendar button: type the date, or pick it from a d-calendar in a popover, which closes on
// a pick. Values come from @internationalized/date.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-date-picker v-model="date" />

import { PopoverAnchor, type DateValue } from "reka-ui"
import type { Matcher } from "reka-ui/date"

import DCalendar from "#/components/d-calendar/index.vue"
import DDateField from "#/components/d-date-field/index.vue"
import DDatePickerTrigger from "#/components/d-date-picker/trigger.vue"
import DPopoverContent from "#/components/d-popover/content.vue"
import DPopover from "#/components/d-popover/index.vue"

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
  modelValue?: T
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
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
const open = defineModel<boolean>("open", { default: false })

// Typed wide: d-date-field and d-calendar also expose reka's own update event through their root
function update(value: DateValue | undefined) {
  if (value) emit("update:modelValue", value as T)
}
function pick(value: DateValue | undefined) {
  update(value)
  open.value = false
}
</script>

<template>
  <d-popover v-model:open="open">
    <PopoverAnchor as-child>
      <d-date-field
        :model-value="modelValue"
        @update:model-value="update"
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
      </d-date-field>
    </PopoverAnchor>
    <d-popover-content align="end">
      <d-calendar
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
