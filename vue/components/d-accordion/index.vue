<script setup lang="ts">
// Stacked sections that open in place, on reka-ui's Accordion. `single` keeps one open at a time:
//   <d-accordion type="multiple">
//     <d-accordion-item value="billing">
//       <d-accordion-trigger>Billing</d-accordion-trigger>
//       <d-accordion-content>...</d-accordion-content>
//     </d-accordion-item>
//   </d-accordion>

import { AccordionRoot } from "reka-ui"

const {
  modelValue,
  type = "single",
  collapsible = true,
  disabled = false,
  defaultValue,
} = defineProps<{
  modelValue?: string | string[]
  type?: "single" | "multiple"
  /** With `single`, lets the open item close again */
  collapsible?: boolean
  disabled?: boolean
  defaultValue?: string | string[]
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: string | string[]] }>()
</script>

<template>
  <AccordionRoot
    :model-value="modelValue"
    @update:model-value="emit('update:modelValue', $event as string | string[])"
    :type="type"
    :collapsible="collapsible"
    :disabled="disabled"
    :default-value="defaultValue"
    class="flex flex-col"
  >
    <slot />
  </AccordionRoot>
</template>
