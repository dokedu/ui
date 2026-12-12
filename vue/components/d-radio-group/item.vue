<script setup lang="ts">
// One option in a d-radio-group, with its text from `label` or the default slot; clicking the text selects it

import { RadioGroupItem } from "reka-ui"
import type { AcceptableValue } from "reka-ui"
import { inject } from "vue"

import DRadioGroupIndicator from "#/components/d-radio-group/indicator.vue"
import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const {
  value,
  label,
  disabled = false,
} = defineProps<{
  value: AcceptableValue
  label?: string
  disabled?: boolean
}>()
defineSlots<{ default?: () => unknown }>()

// The group carries the field's id; each item only mirrors its invalid state
const field = inject(fieldKey, undefined)
</script>

<template>
  <label
    class="group/label inline-flex items-start gap-2 text-sm leading-5 text-neutral-strong select-none has-disabled:cursor-not-allowed has-disabled:opacity-40"
  >
    <RadioGroupItem
      :value="value"
      :disabled="disabled"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
      class="group/radio mt-0.5 flex size-4 shrink-0 rounded-full outline-none disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-solid focus-visible:outline-offset-1 focus-visible:outline-(--ring-color-focus)"
    >
      <d-radio-group-indicator class="group-enabled/radio:group-active/label:scale-90" />
    </RadioGroupItem>
    <span v-if="label || $slots.default" class="min-w-0" :class="field?.invalid && 'text-danger'"
      ><slot>{{ label }}</slot></span
    >
  </label>
</template>
