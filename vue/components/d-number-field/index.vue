<script setup lang="ts">
// A number input with minus and plus buttons, looking like d-input. Arrow keys, Page Up/Down and Home/End step it;
// `format-options` formats the shown value (currency, percent, units) through Intl.NumberFormat.
// A button inside (calendar, show password) drops its own focus ring for a tint: the field already shows focus

import { NumberFieldDecrement, NumberFieldIncrement, NumberFieldInput, NumberFieldRoot } from "reka-ui"
import { computed, inject } from "vue"

import { fieldKey } from "#/utils/field"
import DIconMinus from "#icons/minus"
import DIconPlus from "#icons/plus"

defineOptions({ inheritAttrs: false })

const {
  modelValue,
  placeholder,
  min,
  max,
  step = 1,
  formatOptions,
  locale,
  size = "md",
  disabled = false,
} = defineProps<{
  modelValue?: number
  placeholder?: string
  min?: number
  max?: number
  step?: number
  formatOptions?: Intl.NumberFormatOptions
  locale?: string
  size?: "md" | "sm"
  disabled?: boolean
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
// Clearing the field keeps the last number, so the model stays a number
const emit = defineEmits<{ "update:modelValue": [value: number] }>()

const field = inject(fieldKey, undefined)

// Reka keeps the steppers out of the tab order. They dim at min and max, but not again when the whole field is
// disabled, since the root already dims everything.
const stepper = computed(() => [
  "flex shrink-0 items-center justify-center rounded-md text-neutral-subtle outline-none hover:bg-tint hover:text-neutral-strong data-pressed:bg-tint-strong disabled:pointer-events-none not-in-data-disabled:disabled:opacity-40 [&>svg]:size-3.5",
  size === "md" ? "size-6" : "size-5",
])
</script>

<template>
  <NumberFieldRoot
    :id="field?.id"
    :model-value="modelValue"
    @update:model-value="$event !== undefined && emit('update:modelValue', $event)"
    :min="min"
    :max="max"
    :step="step"
    :format-options="formatOptions"
    :locale="locale"
    :disabled="disabled"
    class="flex w-full min-w-0 items-center text-sm text-neutral-strong rounded-lg material-default [&_button:focus-visible]:outline-none [&_button:focus-visible]:text-neutral-strong [&_button:focus-visible>span:first-child]:bg-tint not-data-disabled:not-focus-within:hover:[--material-edge:var(--shadow-ring-strong-color)] data-disabled:cursor-not-allowed data-disabled:opacity-40 not-has-aria-invalid:focus-within:[--material-edge:var(--ring-color-focus)] not-has-aria-invalid:focus-within:[--material-halo-color:var(--ring-color-focus-subtle)] not-has-aria-invalid:focus-within:[--material-halo-width:2px] has-aria-invalid:[--material-edge:var(--ring-color-danger)] has-aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] has-aria-invalid:[--material-halo-width:2px]"
    :class="size === 'md' ? 'h-8 gap-1 px-1' : 'h-7 gap-0.5 px-1'"
  >
    <NumberFieldDecrement :class="stepper">
      <d-icon-minus />
    </NumberFieldDecrement>
    <NumberFieldInput
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="{ placeholder, ...$attrs }"
      class="w-full min-w-0 bg-transparent text-center text-neutral-strong tabular-nums outline-none placeholder:text-neutral-weak"
    />
    <NumberFieldIncrement :class="stepper">
      <d-icon-plus />
    </NumberFieldIncrement>
  </NumberFieldRoot>
</template>
