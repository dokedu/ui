<script setup lang="ts">
// A button inside (calendar, show password) drops its own focus ring for a tint: the field already shows focus

import { inject } from "vue"

import { fieldKey } from "#/utils/field"

defineOptions({ inheritAttrs: false })

const { size = "md" } = defineProps<{ size?: "md" | "sm" }>()
const model = defineModel<string>({ default: "" })
defineSlots<{ leading?: () => unknown; trailing?: () => unknown }>()

const field = inject(fieldKey, undefined)
</script>

<template>
  <label
    class="flex w-full min-w-0 items-center text-sm text-neutral-strong rounded-lg material-default [&_button:focus-visible]:outline-none [&_button:focus-visible]:text-neutral-strong [&_button:focus-visible>span:first-child]:bg-tint not-has-disabled:not-focus-within:hover:[--material-edge:var(--shadow-ring-strong-color)] has-disabled:cursor-not-allowed has-disabled:opacity-40 not-has-aria-invalid:focus-within:[--material-edge:var(--ring-color-focus)] not-has-aria-invalid:focus-within:[--material-halo-color:var(--ring-color-focus-subtle)] not-has-aria-invalid:focus-within:[--material-halo-width:2px] has-aria-invalid:[--material-edge:var(--ring-color-danger)] has-aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] has-aria-invalid:[--material-halo-width:2px]"
    :class="size === 'md' ? 'h-8' : 'h-7'"
  >
    <span
      v-if="$slots.leading"
      class="flex shrink-0 items-center justify-center text-neutral-weak"
      :class="size === 'md' ? 'pl-2.5' : 'pl-2'"
    >
      <slot name="leading" />
    </span>
    <input
      :id="field?.id"
      v-model="model"
      :aria-describedby="field?.describedBy"
      :aria-invalid="field?.invalid || undefined"
      v-bind="$attrs"
      class="h-full w-full min-w-0 bg-transparent text-neutral-strong outline-none placeholder:text-neutral-weak"
      :class="[
        size === 'md' ? ($slots.leading ? 'pl-2' : 'pl-2.5') : $slots.leading ? 'pl-1.5' : 'pl-2',
        size === 'md' ? ($slots.trailing ? 'pr-2' : 'pr-2.5') : $slots.trailing ? 'pr-1.5' : 'pr-2',
      ]"
    />
    <span
      v-if="$slots.trailing"
      class="flex shrink-0 items-center justify-center text-neutral-weak"
      :class="size === 'md' ? 'pr-2.5' : 'pr-2'"
    >
      <slot name="trailing" />
    </span>
  </label>
</template>
