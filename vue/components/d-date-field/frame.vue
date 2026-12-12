<script setup lang="ts">
// The d-input look for a reka date, date range or time field root, shared by d-date-field, d-date-range-field and
// d-time-field. The reka root goes inside and becomes the styled element, since it also renders a hidden form input
// and so can't take as-child itself:
//   <d-date-field-frame :size="size"><DateFieldRoot>...</DateFieldRoot></d-date-field-frame>
// Reka marks the root invalid itself for dates outside min, max or unavailable, and d-field through aria.
// A button inside (calendar, show password) drops its own focus ring for a tint: the field already shows focus

import { Primitive } from "reka-ui"

const { size = "md", trailing = false } = defineProps<{
  size?: "md" | "sm"
  /** Tightens the end padding around a trailing button */
  trailing?: boolean
}>()
</script>

<template>
  <Primitive
    as-child
    class="flex w-full min-w-0 items-center text-sm text-neutral-strong tabular-nums rounded-lg material-default [&_button:focus-visible]:outline-none [&_button:focus-visible]:text-neutral-strong [&_button:focus-visible>span:first-child]:bg-tint not-data-disabled:not-focus-within:hover:[--material-edge:var(--shadow-ring-strong-color)] data-disabled:cursor-not-allowed data-disabled:opacity-40 not-data-invalid:not-aria-invalid:focus-within:[--material-edge:var(--ring-color-focus)] not-data-invalid:not-aria-invalid:focus-within:[--material-halo-color:var(--ring-color-focus-subtle)] not-data-invalid:not-aria-invalid:focus-within:[--material-halo-width:2px] data-invalid:[--material-edge:var(--ring-color-danger)] data-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] data-invalid:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] aria-invalid:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:[--material-halo-width:2px]"
    :class="size === 'md' ? ['h-8 pl-2', trailing ? 'pr-1' : 'pr-2'] : ['h-7 pl-1.5', trailing ? 'pr-0.5' : 'pr-1.5']"
  >
    <slot />
  </Primitive>
</template>
