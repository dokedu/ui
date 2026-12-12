<script setup lang="ts" generic="T extends AcceptableValue">
// Pick one option from a short list; arrow keys move between items:
//   <d-radio-group v-model="role">
//     <d-radio-group-item value="member" label="Member" />
//     <d-radio-group-item value="admin" label="Admin" />
//   </d-radio-group>
// `variant="joined"` joins d-radio-group-card children into one framed list, stacked or side by side.
// Its stack layout has zero specificity, so a layout class on it (`grid grid-cols-3 gap-3`) replaces it.

import { RadioGroupRoot } from "reka-ui"
import type { AcceptableValue } from "reka-ui"
import { inject, provide } from "vue"

import { fieldKey } from "#/utils/field"
import { radioGroupKey } from "#/utils/radio-group"

const {
  modelValue,
  orientation = "vertical",
  variant = "default",
  disabled = false,
} = defineProps<{
  modelValue?: T
  orientation?: "vertical" | "horizontal"
  variant?: "default" | "joined"
  disabled?: boolean
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: T] }>()

const field = inject(fieldKey, undefined)
provide(radioGroupKey, {
  get variant() {
    return variant
  },
  get orientation() {
    return orientation
  },
})
</script>

<template>
  <RadioGroupRoot
    :id="field?.id"
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', $event as T)"
    :orientation="orientation"
    :disabled="disabled"
    :aria-labelledby="field?.labelId"
    :aria-describedby="field?.describedBy"
    :aria-invalid="field?.invalid || undefined"
    class="[:where(&)]:flex"
    :class="
      variant === 'joined'
        ? orientation === 'vertical'
          ? '[:where(&)]:flex-col divide-y divide-neutral-subtle rounded-lg material-default'
          : 'divide-x divide-neutral-subtle rounded-lg material-default'
        : orientation === 'vertical'
          ? '[:where(&)]:flex-col [:where(&)]:gap-2'
          : '[:where(&)]:flex-wrap [:where(&)]:gap-x-4 [:where(&)]:gap-y-2'
    "
  >
    <slot />
  </RadioGroupRoot>
</template>
