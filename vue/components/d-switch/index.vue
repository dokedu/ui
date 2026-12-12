<script setup lang="ts">
// An on/off toggle for settings that apply right away, with optional inline label text (`label` or the default slot)

import { SwitchRoot, SwitchThumb } from "reka-ui"
import { inject } from "vue"

import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const { label, disabled = false } = defineProps<{ label?: string; disabled?: boolean }>()
const model = defineModel<boolean>({ default: false })
defineSlots<{ default?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <label
    class="inline-flex items-start gap-2 text-sm leading-5 text-neutral-strong select-none"
    :class="disabled ? 'cursor-not-allowed opacity-40' : 'cursor-default'"
  >
    <SwitchRoot
      :id="field?.id"
      v-model="model"
      :disabled="disabled"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
      class="group/switch inline-flex shrink-0 items-center rounded-full p-0.5 outline-none transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-solid focus-visible:outline-offset-2 focus-visible:outline-(--ring-color-focus) disabled:cursor-not-allowed aria-invalid:outline-2 aria-invalid:outline-solid aria-invalid:outline-offset-1 aria-invalid:outline-(--ring-color-danger) data-[state=checked]:bg-primary data-[state=unchecked]:bg-neutral-subtle not-disabled:data-[state=unchecked]:hover:bg-neutral motion-reduce:transition-none h-5 w-8"
    >
      <!-- While pressed the thumb stretches toward where it will go: wider, and when on, shifted left by the same
           amount so its right edge stays put -->
      <SwitchThumb
        class="block size-4 rounded-full bg-layer-2 shadow-sm transition-[width,translate] duration-150 ease-out-expo group-active/switch:w-5 data-[state=checked]:translate-x-3 data-[state=checked]:group-active/switch:translate-x-2 motion-reduce:transition-none"
      />
    </SwitchRoot>
    <span v-if="label || $slots.default" class="min-w-0"
      ><slot>{{ label }}</slot></span
    >
  </label>
</template>
