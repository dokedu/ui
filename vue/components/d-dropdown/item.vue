<script setup lang="ts">
// A row in d-dropdown-content. Same tones as d-button.

import { DropdownMenuItem } from "reka-ui"
import type { RouteLocationRaw } from "vue-router"

import DMenuItem from "#/components/d-menu/item.vue"

const {
  tone = "neutral",
  disabled = false,
  to,
} = defineProps<{
  tone?: "neutral" | "danger" | "success" | "warning" | "info" | "purple"
  disabled?: boolean
  /** Makes the item a link; it still closes the menu */
  to?: RouteLocationRaw
}>()

const emit = defineEmits<{ select: [event: Event] }>()
defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
</script>

<template>
  <DropdownMenuItem as-child :disabled="disabled" @select="emit('select', $event)">
    <d-menu-item :tone="tone" :to="to">
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <slot />
      <template v-if="$slots.trailing" #trailing><slot name="trailing" /></template>
    </d-menu-item>
  </DropdownMenuItem>
</template>
