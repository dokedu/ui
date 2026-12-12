<script setup lang="ts" generic="T extends DateValue">
// Types a date segment by segment, looking like d-input; arrow keys step the focused segment. Values come from
// @internationalized/date, and a CalendarDateTime value or `granularity` adds time segments.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-date-field v-model="date" />

import { DateFieldInput, DateFieldRoot, type DateValue } from "reka-ui"
import type { Matcher } from "reka-ui/date"
import { inject } from "vue"

import DDateFieldFrame from "#/components/d-date-field/frame.vue"
import DDateFieldSegment from "#/components/d-date-field/segment.vue"
import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  placeholder,
  granularity,
  hourCycle,
  minValue,
  maxValue,
  isDateUnavailable,
  locale,
  size = "md",
  disabled = false,
  readonly = false,
  required = false,
  name,
} = defineProps<{
  modelValue?: T
  /** The date the empty segments start from when stepped, and that sets their format */
  placeholder?: DateValue
  granularity?: "day" | "hour" | "minute" | "second"
  hourCycle?: 12 | 24
  minValue?: DateValue
  maxValue?: DateValue
  isDateUnavailable?: Matcher
  locale?: string
  size?: "md" | "sm"
  disabled?: boolean
  readonly?: boolean
  required?: boolean
  /** Submits the value with a surrounding form */
  name?: string
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check.
// An incomplete date keeps the last full one, so the model stays a date.
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
const slots = defineSlots<{ trailing?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <d-date-field-frame :size="size" :trailing="!!slots.trailing">
    <DateFieldRoot
      v-slot="{ segments }"
      :id="field?.id"
      :model-value="modelValue"
      @update:model-value="$event && emit('update:modelValue', $event as T)"
      :default-placeholder="placeholder"
      :granularity="granularity"
      :hour-cycle="hourCycle"
      :min-value="minValue"
      :max-value="maxValue"
      :is-date-unavailable="isDateUnavailable"
      :locale="locale"
      :disabled="disabled"
      :readonly="readonly"
      :required="required"
      :name="name"
      :aria-labelledby="field?.labelId"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
    >
      <div class="flex min-w-0 flex-1 items-center overflow-hidden">
        <DateFieldInput v-for="(segment, index) in segments" :key="index" :part="segment.part" as-child>
          <d-date-field-segment :literal="segment.part === 'literal'">{{ segment.value }}</d-date-field-segment>
        </DateFieldInput>
      </div>
      <slot name="trailing" />
    </DateFieldRoot>
  </d-date-field-frame>
</template>
