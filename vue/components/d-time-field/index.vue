<script setup lang="ts" generic="T extends TimeValue">
// Types a time segment by segment, looking like d-input; arrow keys step the focused segment. Values come from
// @internationalized/date (`new Time(9, 30)`).
// Hold values in shallowRef, since ref() unwraps the date classes and their types stop matching:
//   <d-time-field v-model="time" />

import { TimeFieldInput, TimeFieldRoot, type TimeValue } from "reka-ui"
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
  locale,
  size = "md",
  disabled = false,
  readonly = false,
  required = false,
  name,
} = defineProps<{
  modelValue?: T
  /** The time the empty segments start from when stepped */
  placeholder?: TimeValue
  granularity?: "hour" | "minute" | "second"
  hourCycle?: 12 | 24
  minValue?: TimeValue
  maxValue?: TimeValue
  locale?: string
  size?: "md" | "sm"
  disabled?: boolean
  readonly?: boolean
  required?: boolean
  /** Submits the value with a surrounding form */
  name?: string
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check.
// An incomplete time keeps the last full one, so the model stays a time.
const emit = defineEmits<{ "update:modelValue": [value: T] }>()
const slots = defineSlots<{ trailing?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <d-date-field-frame :size="size" :trailing="!!slots.trailing">
    <TimeFieldRoot
      v-slot="{ segments }"
      :id="field?.id"
      :model-value="modelValue"
      @update:model-value="$event && emit('update:modelValue', $event as T)"
      :default-placeholder="placeholder"
      :granularity="granularity"
      :hour-cycle="hourCycle"
      :min-value="minValue"
      :max-value="maxValue"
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
        <TimeFieldInput v-for="(segment, index) in segments" :key="index" :part="segment.part" as-child>
          <d-date-field-segment :literal="segment.part === 'literal'">{{ segment.value }}</d-date-field-segment>
        </TimeFieldInput>
      </div>
      <slot name="trailing" />
    </TimeFieldRoot>
  </d-date-field-frame>
</template>
