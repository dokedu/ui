<script setup lang="ts">
// A checkbox with optional inline label text (`label` or the default slot); clicking the text toggles it too.
// `indeterminate` shows a dash for a partly checked parent; clicking it checks it.

import { CheckboxIndicator, CheckboxRoot } from "reka-ui"
import { ref, computed, watch, inject } from "vue"

import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const {
  label,
  indeterminate = false,
  disabled = false,
} = defineProps<{
  label?: string
  indeterminate?: boolean
  disabled?: boolean
}>()
const model = defineModel<boolean>({ default: false })
defineSlots<{ default?: () => unknown }>()

const field = inject(fieldKey, undefined)

const paths = { check: "M3.5 8.5L6.5 11.5L12.5 4.5", minus: "M3.5 8L8 8L12.5 8" }
const mark = computed(() => (indeterminate ? "minus" : model.value ? "check" : undefined))
const shape = ref<"check" | "minus">(mark.value ?? "check")
const bend = ref(false)
watch(mark, (next, previous) => {
  if (!next) return
  bend.value = previous !== undefined
  shape.value = next
})
</script>

<template>
  <label
    class="group/label inline-flex items-start gap-2 text-sm leading-5 text-neutral-strong select-none"
    :class="disabled ? 'cursor-not-allowed opacity-40' : 'cursor-default'"
  >
    <CheckboxRoot
      :id="field?.id"
      :model-value="indeterminate ? 'indeterminate' : model"
      :disabled="disabled"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
      class="group/checkbox relative mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-sm bg-neutral-subtle transition-[background-color,scale] duration-150 ease-out not-disabled:group-active/label:scale-90 motion-reduce:transition-none text-on-primary outline-none not-disabled:hover:bg-neutral disabled:cursor-not-allowed data-[state=checked]:bg-primary data-[state=indeterminate]:bg-primary not-disabled:data-[state=checked]:hover:bg-primary not-disabled:data-[state=indeterminate]:hover:bg-primary focus-visible:outline-2 focus-visible:outline-solid focus-visible:outline-offset-1 focus-visible:outline-(--ring-color-focus) aria-invalid:data-[state=unchecked]:bg-danger aria-invalid:ring-2 aria-invalid:ring-danger-subtle"
      @update:model-value="model = $event === true"
    >
      <span
        aria-hidden="true"
        class="absolute inset-px rounded-[3px] bg-layer-2 transition-opacity duration-150 ease-out group-data-[state=checked]/checkbox:opacity-0 group-data-[state=indeterminate]/checkbox:opacity-0 motion-reduce:transition-none"
      />
      <CheckboxIndicator force-mount class="relative flex items-center justify-center">
        <svg
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
          class="size-3 scale-75 text-neutral-weak opacity-40 transition-[scale,opacity] duration-200 ease-out-expo not-group-data-disabled/checkbox:group-hover/label:scale-90 group-data-[state=checked]/checkbox:scale-100 group-data-[state=checked]/checkbox:text-on-primary group-data-[state=checked]/checkbox:opacity-100 group-data-[state=indeterminate]/checkbox:scale-100 group-data-[state=indeterminate]/checkbox:text-on-primary group-data-[state=indeterminate]/checkbox:opacity-100 motion-reduce:transition-none"
        >
          <path
            pathLength="1"
            :style="{ d: `path('${paths[shape]}')` }"
            :class="bend ? 'transition-[d,stroke-dashoffset]' : 'transition-[stroke-dashoffset]'"
            class="duration-200 ease-out [stroke-dasharray:1] [stroke-dashoffset:1] not-group-data-disabled/checkbox:group-hover/label:[stroke-dashoffset:0] group-data-[state=checked]/checkbox:[stroke-dashoffset:0] group-data-[state=indeterminate]/checkbox:[stroke-dashoffset:0] motion-reduce:transition-none"
          />
        </svg>
      </CheckboxIndicator>
    </CheckboxRoot>
    <span v-if="label || $slots.default" class="min-w-0" :class="field?.invalid && 'text-danger'"
      ><slot>{{ label }}</slot></span
    >
  </label>
</template>
