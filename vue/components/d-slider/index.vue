<script setup lang="ts">
// Picks a number, or a range with two values, by dragging along a track. v-model is always an array: [50] or [20, 80].

import { SliderRange, SliderRoot, SliderThumb, SliderTrack } from "reka-ui"
import { inject } from "vue"

import { fieldKey } from "#/utils/field"

const {
  min = 0,
  max = 100,
  step = 1,
  size = "md",
  disabled = false,
} = defineProps<{
  min?: number
  max?: number
  step?: number
  size?: "md" | "sm"
  disabled?: boolean
}>()
const model = defineModel<number[]>({ default: () => [0] })
const emit = defineEmits<{ commit: [value: number[]] }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <SliderRoot
    :id="field?.id"
    :model-value="model"
    @update:model-value="model = $event ?? []"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    class="relative flex w-full touch-none items-center select-none data-disabled:cursor-not-allowed data-disabled:opacity-40"
    :class="size === 'md' ? 'h-5' : 'h-4'"
    @value-commit="emit('commit', $event)"
  >
    <SliderTrack class="relative h-1 grow overflow-hidden rounded-full bg-neutral-subtle">
      <SliderRange class="absolute h-full rounded-full bg-primary" />
    </SliderTrack>
    <!-- Thumbs are what gets focus, so they carry the field's description and invalid state -->
    <SliderThumb
      v-for="(_, index) in model"
      :key="index"
      :aria-labelledby="field?.labelId"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      class="block rounded-full outline-none material-default not-data-disabled:hover:[--material-edge:var(--shadow-ring-strong-color)] not-aria-invalid:focus-visible:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus-visible:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus-visible:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
      :class="size === 'md' ? 'size-4' : 'size-3.5'"
    />
  </SliderRoot>
</template>
