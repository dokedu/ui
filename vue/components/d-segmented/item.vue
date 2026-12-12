<script setup lang="ts">
// A d-pill-item, so it looks like a pill d-tabs-trigger; icon-only items are square, give them an aria-label

import { ToggleGroupItem } from "reka-ui"

import DPillItem from "#/components/d-pill/item.vue"

const { value, disabled = false } = defineProps<{ value: string; disabled?: boolean }>()
const slots = defineSlots<{ default?: () => unknown; leading?: () => unknown; trailing?: () => unknown }>()
</script>

<template>
  <ToggleGroupItem :value="value" :disabled="disabled" as-child>
    <d-pill-item>
      <template v-if="slots.leading" #leading><slot name="leading" /></template>
      <template v-if="slots.default" #default><slot /></template>
      <template v-if="slots.trailing" #trailing><slot name="trailing" /></template>
    </d-pill-item>
  </ToggleGroupItem>
</template>
