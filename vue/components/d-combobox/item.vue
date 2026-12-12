<script setup lang="ts">
import { ComboboxItem } from "reka-ui"
import type { AcceptableValue } from "reka-ui"
import type { RouteLocationRaw } from "vue-router"

import DMenuItem from "#/components/d-menu/item.vue"

const {
  value,
  disabled = false,
  textValue,
  to,
} = defineProps<{
  value: AcceptableValue
  disabled?: boolean
  /** What the search matches against; defaults to the item's text */
  textValue?: string
  /** Makes the item a link: picking it also navigates */
  to?: RouteLocationRaw
}>()
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()

// A modified click opens the link elsewhere, so this page keeps its value and the list stays open
function onSelect(event: CustomEvent<{ originalEvent: Event }>) {
  const original = event.detail.originalEvent
  if (
    to !== undefined &&
    original instanceof MouseEvent &&
    (original.metaKey || original.ctrlKey || original.shiftKey)
  ) {
    event.preventDefault()
  }
}
</script>

<template>
  <!-- Enter clicks the highlighted item, so a link navigates by keyboard too -->
  <ComboboxItem :value="value" :disabled="disabled" :text-value="textValue" as-child @select="onSelect">
    <d-menu-item :to="to" check>
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <slot />
    </d-menu-item>
  </ComboboxItem>
</template>
