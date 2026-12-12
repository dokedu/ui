<script setup lang="ts">
// A command in d-combobox's #footer, e.g. "New project": the arrow keys reach it like an item, the search never hides
// it, it never changes the value, and it closes the list after it runs. A listbox item rather than a combobox item,
// because reka-ui's filtering only applies to the latter.

import { injectComboboxRootContext, ListboxItem } from "reka-ui"
import { useId } from "vue"
import type { RouteLocationRaw } from "vue-router"

import DMenuItem from "#/components/d-menu/item.vue"

const { to, disabled = false } = defineProps<{
  /** Makes the action a link */
  to?: RouteLocationRaw
  disabled?: boolean
}>()

const emit = defineEmits<{ select: [event: Event] }>()
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()

const combobox = injectComboboxRootContext()
// A value of its own that no option has
const value = `d-combobox-action:${useId()}`

function onSelect(event: CustomEvent<{ originalEvent: Event }>) {
  event.preventDefault()
  const original = event.detail.originalEvent
  // A modified click opens the link elsewhere; the list stays
  if (
    to !== undefined &&
    original instanceof MouseEvent &&
    (original.metaKey || original.ctrlKey || original.shiftKey)
  ) {
    return
  }
  emit("select", event)
  combobox.onOpenChange(false)
}
</script>

<template>
  <ListboxItem :value="value" :disabled="disabled" as-child @select="onSelect">
    <d-menu-item :to="to">
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <slot />
    </d-menu-item>
  </ListboxItem>
</template>
