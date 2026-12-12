<script setup lang="ts">
// Picks exactly one of a few options (view mode, period), on reka-ui's ToggleGroup:
//   <d-segmented v-model="view" aria-label="View">
//     <d-segmented-item value="list">List</d-segmented-item>
//     <d-segmented-item value="board">Board</d-segmented-item>
//   </d-segmented>
// The selection slides from item to item; `static` switches it in place.

import { ToggleGroupRoot } from "reka-ui"
import type { AcceptableValue } from "reka-ui"

import DPill from "#/components/d-pill/index.vue"

const {
  modelValue,
  size = "md",
  disabled = false,
  static: still = false,
} = defineProps<{
  modelValue?: string
  size?: "md" | "sm"
  disabled?: boolean
  /** Switches the selection in place instead of sliding it */
  static?: boolean
}>()
// Not defineModel: its update event would include undefined, so v-model on a plain ref wouldn't type-check
const emit = defineEmits<{ "update:modelValue": [value: string] }>()

// A single ToggleGroup lets the pressed item be clicked off; a segmented control always has a choice
function update(value: AcceptableValue | AcceptableValue[]) {
  if (typeof value === "string" && value !== "") emit("update:modelValue", value)
}
</script>

<template>
  <ToggleGroupRoot type="single" :model-value="modelValue" :disabled="disabled" as-child @update:model-value="update">
    <d-pill :size="size" :static="still"><slot /></d-pill>
  </ToggleGroupRoot>
</template>
