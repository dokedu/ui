<script setup lang="ts">
// A row in d-dropdown-content that turns something on or off (a column, a filter), with a check while it's on.
// Selecting it closes the menu; call preventDefault() on `select` to keep it open for more changes.

import { DropdownMenuCheckboxItem } from "reka-ui"

import DMenuItem from "#/components/d-menu/item.vue"

const { disabled = false } = defineProps<{ disabled?: boolean }>()
const model = defineModel<boolean>({ default: false })
const emit = defineEmits<{ select: [event: Event] }>()
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()
</script>

<template>
  <DropdownMenuCheckboxItem
    as-child
    :model-value="model"
    :disabled="disabled"
    @update:model-value="model = $event === true"
    @select="emit('select', $event)"
  >
    <d-menu-item check>
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <slot />
    </d-menu-item>
  </DropdownMenuCheckboxItem>
</template>
