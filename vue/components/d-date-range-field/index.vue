<script setup lang="ts">
// Types a start and an end date in one field, looking like d-input. The value is a `{ start, end }` pair of
// @internationalized/date values.
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-date-range-field v-model="range" />

import { DateRangeFieldInput, DateRangeFieldRoot, type DateRange, type DateValue } from "reka-ui"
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
  modelValue?: DateRange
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
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: DateRange] }>()
const slots = defineSlots<{ trailing?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <d-date-field-frame :size="size" :trailing="!!slots.trailing">
    <DateRangeFieldRoot
      v-slot="{ segments }"
      :id="field?.id"
      :model-value="modelValue"
      @update:model-value="emit('update:modelValue', $event)"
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
        <template v-for="type in ['start', 'end'] as const" :key="type">
          <span v-if="type === 'end'" aria-hidden="true" class="px-1.5 text-neutral-weak">–</span>
          <DateRangeFieldInput
            v-for="(segment, index) in segments[type]"
            :key="index"
            :part="segment.part"
            :type="type"
            as-child
          >
            <d-date-field-segment :literal="segment.part === 'literal'">{{ segment.value }}</d-date-field-segment>
          </DateRangeFieldInput>
        </template>
      </div>
      <slot name="trailing" />
    </DateRangeFieldRoot>
  </d-date-field-frame>
</template>
