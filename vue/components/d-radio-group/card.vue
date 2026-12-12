<script setup lang="ts">
// A larger option in a d-radio-group: the whole card is the radio, with a title, description and optional leading icon.
// In a joined group it becomes one segment of a framed list:
//   <d-radio-group v-model="plan" class="grid grid-cols-3 gap-3">
//     <d-radio-group-card value="team" title="Team" description="Up to 20 members">
//       <template #leading><d-icon-users class="size-4" /></template>
//     </d-radio-group-card>
//   </d-radio-group>

import { RadioGroupItem } from "reka-ui"
import type { AcceptableValue } from "reka-ui"
import { computed, inject } from "vue"

import DRadioGroupIndicator from "#/components/d-radio-group/indicator.vue"
import { buttonStyles } from "#/utils/button-styles"
import { fieldKey } from "#/utils/field"
import { radioGroupKey } from "#/utils/radio-group"

const {
  value,
  title,
  description,
  disabled = false,
} = defineProps<{
  value: AcceptableValue
  title?: string
  description?: string
  disabled?: boolean
}>()
defineSlots<{ default?: () => unknown; description?: () => unknown; leading?: () => unknown }>()

const field = inject(fieldKey, undefined)
const group = inject(radioGroupKey, undefined)
const joined = computed(() => group?.variant === "joined")
</script>

<template>
  <RadioGroupItem
    :value="value"
    :disabled="disabled"
    :aria-invalid="field?.invalid || undefined"
    class="group/radio group/button relative isolate flex w-full items-start gap-3 p-3 text-left text-sm leading-5 outline-none select-none disabled:pointer-events-none disabled:opacity-40"
    :class="
      joined
        ? (group?.orientation === 'horizontal'
            ? 'flex-1 first:rounded-l-lg last:rounded-r-lg '
            : 'first:rounded-t-lg last:rounded-b-lg ') +
          'focus-visible:z-10 focus-visible:ring-2 focus-visible:ring-focus focus-visible:ring-inset aria-invalid:focus-visible:ring-danger'
        : 'rounded-lg not-disabled:hover:[--material-edge:var(--shadow-ring-strong-color)] data-[state=checked]:[--material-edge:var(--ring-color-neutral-strong)] not-disabled:data-[state=checked]:hover:[--material-edge:var(--ring-color-neutral-strong)] not-aria-invalid:focus-visible:[--material-edge:var(--ring-color-focus)] not-aria-invalid:focus-visible:[--material-halo-color:var(--ring-color-focus-subtle)] not-aria-invalid:focus-visible:[--material-halo-width:2px] aria-invalid:[--material-edge:var(--ring-color-danger)] not-disabled:aria-invalid:hover:[--material-edge:var(--ring-color-danger)] aria-invalid:focus-visible:[--material-halo-color:var(--ring-color-danger-subtle)] aria-invalid:focus-visible:[--material-halo-width:2px]'
    "
  >
    <span
      v-if="joined"
      aria-hidden="true"
      class="pointer-events-none absolute inset-0 -z-10 rounded-[inherit] group-hover/radio:bg-tint-subtle group-data-[state=checked]/radio:bg-tint"
    />
    <span
      v-else
      aria-hidden="true"
      :class="[buttonStyles.surface, buttonStyles.outline]"
      class="group-data-[state=checked]/radio:bg-(image:--outline-hover) group-data-[state=checked]/radio:[--outline-hover:linear-gradient(var(--background-color-tint),var(--background-color-tint))]"
    />
    <span v-if="$slots.leading" class="flex h-5 shrink-0 items-center text-neutral-subtle">
      <slot name="leading" />
    </span>
    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
      <span v-if="title || $slots.default" class="font-medium text-neutral-strong"
        ><slot>{{ title }}</slot></span
      >
      <span v-if="description || $slots.description" class="text-neutral-subtle"
        ><slot name="description">{{ description }}</slot></span
      >
    </span>
    <d-radio-group-indicator class="mt-0.5" />
  </RadioGroupItem>
</template>
