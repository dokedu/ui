<script setup lang="ts">
import { SelectItem, SelectItemText } from "reka-ui"
import type { AcceptableValue } from "reka-ui"

import DMenuItem from "#/components/d-menu/item.vue"

const {
  value,
  disabled = false,
  textValue,
} = defineProps<{
  value: AcceptableValue
  disabled?: boolean
  /** Used for typeahead when the label isn't plain text */
  textValue?: string
}>()
defineSlots<{ default?: () => unknown; leading?: () => unknown }>()
</script>

<template>
  <SelectItem :value="value" :disabled="disabled" :text-value="textValue" as-child>
    <d-menu-item check>
      <!-- Outside SelectItemText, so the trigger shows only the label -->
      <template v-if="$slots.leading" #leading><slot name="leading" /></template>
      <SelectItemText><slot /></SelectItemText>
    </d-menu-item>
  </SelectItem>
</template>
