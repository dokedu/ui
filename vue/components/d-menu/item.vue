<script setup lang="ts">
// The shared look of every menu row (dropdown, context menu, select, combobox), with the same tones as d-button. An
// internal building block: those render it through reka-ui's `as-child`.

import { computed } from "vue"
import type { RouteLocationRaw } from "vue-router"

import NavigationLink from "#/navigation-link.vue"
import DIconCheck from "#icons/check"

const {
  tone = "neutral",
  to,
  check = false,
} = defineProps<{
  tone?: "neutral" | "danger" | "success" | "warning" | "info" | "purple"
  to?: RouteLocationRaw
  /** Keeps room for a trailing check, shown while the row has data-state="checked" (set by reka-ui's select and listbox items) */
  check?: boolean
}>()
defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()

const tones = {
  neutral: {
    item: "text-neutral-strong data-highlighted:bg-surface-hover data-highlighted:active:bg-surface-pressed",
    icon: "text-neutral-subtle",
  },
  danger: { item: "text-danger data-highlighted:bg-danger-subtle-hover", icon: "text-danger" },
  success: { item: "text-success data-highlighted:bg-success-subtle-hover", icon: "text-success" },
  warning: { item: "text-warn data-highlighted:bg-warn-subtle-hover", icon: "text-warn" },
  info: { item: "text-info data-highlighted:bg-info-subtle-hover", icon: "text-info" },
  purple: { item: "text-purple-strong data-highlighted:bg-purple-subtle-hover", icon: "text-purple-strong" },
} as const

const classes = computed(() => [
  "group/menu-item flex min-h-8 cursor-default items-center gap-2 rounded-lg py-1 outline-none select-none data-disabled:cursor-not-allowed data-disabled:opacity-50",
  check ? "relative pr-8 pl-2" : "pr-2.5 pl-2",
  tones[tone].item,
])
</script>

<template>
  <NavigationLink v-if="to !== undefined" :to="to" :class="classes">
    <span
      v-if="$slots.leading"
      class="-mx-1 flex size-6 shrink-0 items-center justify-center p-0.5 [&>[data-avatar]]:size-5 [&>[data-avatar]]:text-[0.5625rem] [&>svg]:size-4"
      :class="tones[tone].icon"
    >
      <slot name="leading" />
    </span>
    <span class="min-w-0 flex-1 truncate"><slot /></span>
    <span v-if="$slots.trailing" class="ml-auto flex shrink-0 items-center text-neutral-weak">
      <slot name="trailing" />
    </span>
    <d-icon-check v-if="check" class="absolute right-2.5 hidden size-4 group-data-[state=checked]/menu-item:block" />
  </NavigationLink>
  <div v-else :class="classes">
    <span
      v-if="$slots.leading"
      class="-mx-1 flex size-6 shrink-0 items-center justify-center p-0.5 [&>[data-avatar]]:size-5 [&>[data-avatar]]:text-[0.5625rem] [&>svg]:size-4"
      :class="tones[tone].icon"
    >
      <slot name="leading" />
    </span>
    <span class="min-w-0 flex-1 truncate"><slot /></span>
    <span v-if="$slots.trailing" class="ml-auto flex shrink-0 items-center text-neutral-weak">
      <slot name="trailing" />
    </span>
    <d-icon-check v-if="check" class="absolute right-2.5 hidden size-4 group-data-[state=checked]/menu-item:block" />
  </div>
</template>
